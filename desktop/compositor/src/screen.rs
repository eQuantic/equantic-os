//! The screen: one display driven through KMS, drawn in software.
//!
//! Frames are drawn by pixman into dumb buffers from a small swapchain and
//! shown with an atomic commit (or a legacy page flip). A frame is in flight
//! until its vblank event; only then can the next one be shown, and clients
//! get their frame callbacks.

use crate::state::State;
use smithay::{
    backend::{
        allocator::{
            Fourcc, Modifier, Slot, Swapchain,
            dmabuf::{AsDmabuf, Dmabuf},
            dumb::{DumbAllocator, DumbBuffer},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmSurface, PlaneConfig, PlaneState,
            dumb::{DumbFramebuffer, framebuffer_from_dumb_buffer},
        },
        renderer::pixman::PixmanRenderer,
        session::{Session, libseat::LibSeatSession},
        udev::{all_gpus, primary_gpu},
    },
    output::{Mode, Output, PhysicalProperties, Subpixel},
    reexports::{
        calloop::LoopHandle,
        drm::control::{Device as ControlDevice, ModeTypeFlags, connector, crtc},
        rustix::fs::OFlags,
        wayland_server::DisplayHandle,
    },
    utils::{DeviceFd, Rectangle, Transform},
};
use std::{error::Error, path::PathBuf};

/// What one swapchain buffer carries besides itself: its dmabuf, which
/// pixman draws into, and its KMS framebuffer, which the display scans out.
struct Attached {
    dmabuf: Dmabuf,
    framebuffer: DumbFramebuffer,
}

pub struct Screen {
    pub output: Output,
    pub renderer: PixmanRenderer,
    /// e.g. "Virtual-1"
    pub connector_name: String,
    pub mode: Mode,
    fd: DrmDeviceFd,
    _device: DrmDevice,
    surface: DrmSurface,
    swapchain: Swapchain<DumbAllocator>,
    /// Shown by the next vblank.
    pending: Option<Slot<DumbBuffer>>,
    /// On the screen now; kept so the swapchain does not hand it out.
    shown: Option<Slot<DumbBuffer>>,
    /// The first frame sets the mode; later ones only flip.
    mode_set: bool,
    active: bool,
}

impl Screen {
    pub fn open(
        mut session: LibSeatSession,
        handle: &LoopHandle<'static, State>,
        display: &DisplayHandle,
    ) -> Result<Self, Box<dyn Error>> {
        let seat = session.seat();
        let path: PathBuf = match primary_gpu(&seat)? {
            Some(path) => path,
            None => all_gpus(&seat)?.into_iter().next().ok_or("no display device (/dev/dri/card*)")?,
        };
        let fd = session
            .open(&path, OFlags::RDWR | OFlags::CLOEXEC | OFlags::NOCTTY | OFlags::NONBLOCK)
            .map_err(|e| format!("open {}: {e}", path.display()))?;
        let fd = DrmDeviceFd::new(DeviceFd::from(fd));
        let (mut device, events) = DrmDevice::new(fd.clone(), true)?;

        // The first connected display with a mode, its preferred mode, and a
        // CRTC that can drive it.
        let resources = fd.resource_handles()?;
        let (connector, mode) = resources
            .connectors()
            .iter()
            .filter_map(|handle| fd.get_connector(*handle, true).ok())
            .filter(|info| info.state() == connector::State::Connected && !info.modes().is_empty())
            .map(|info| {
                let mode = info
                    .modes()
                    .iter()
                    .find(|m| m.mode_type().contains(ModeTypeFlags::PREFERRED))
                    .copied()
                    .unwrap_or(info.modes()[0]);
                (info, mode)
            })
            .next()
            .ok_or("no connected display")?;
        let crtc: crtc::Handle = connector
            .encoders()
            .iter()
            .filter_map(|e| fd.get_encoder(*e).ok())
            .flat_map(|encoder| resources.filter_crtcs(encoder.possible_crtcs()))
            .next()
            .ok_or("no CRTC can drive the display")?;
        let surface = device.create_surface(crtc, mode, &[connector.handle()])?;

        let connector_name = format!("{}-{}", connector.interface().as_str(), connector.interface_id());
        let (w_mm, h_mm) = connector.size().unwrap_or((0, 0));
        let output = Output::new(
            connector_name.clone(),
            PhysicalProperties {
                size: (w_mm as i32, h_mm as i32).into(),
                subpixel: Subpixel::Unknown,
                make: "eQuanticOS".into(),
                model: connector_name.clone(),
            },
        );
        let mode = Mode::from(mode);
        output.create_global::<State>(display);
        output.change_current_state(Some(mode), Some(Transform::Normal), None, Some((0, 0).into()));
        output.set_preferred(mode);

        let (w, h) = (mode.size.w as u32, mode.size.h as u32);
        let swapchain = Swapchain::new(DumbAllocator::new(fd.clone()), w, h, Fourcc::Xrgb8888, vec![Modifier::Linear]);

        handle.insert_source(events, |event, _, state| match event {
            DrmEvent::VBlank(_) => state.frame_shown(),
            DrmEvent::Error(error) => tracing::error!("display: {error}"),
        })?;

        Ok(Screen {
            output,
            renderer: PixmanRenderer::new()?,
            connector_name,
            mode,
            fd,
            _device: device,
            surface,
            swapchain,
            pending: None,
            shown: None,
            mode_set: false,
            active: true,
        })
    }

    /// Whether a new frame can be drawn now: the session has the display and
    /// no frame is waiting for its vblank.
    pub fn can_draw(&self) -> bool {
        self.active && self.pending.is_none()
    }

    /// A buffer to draw the next frame into, with its age for damage tracking.
    pub fn next_buffer(&mut self) -> Result<(Slot<DumbBuffer>, usize), Box<dyn Error>> {
        let slot = self.swapchain.acquire()?.ok_or("every buffer is in use")?;
        if slot.userdata().get::<Attached>().is_none() {
            let dmabuf = slot.export()?;
            let framebuffer = framebuffer_from_dumb_buffer(&self.fd, &slot, true)?;
            slot.userdata().insert_if_missing(|| Attached { dmabuf, framebuffer });
        }
        let age = slot.age() as usize;
        Ok((slot, age))
    }

    pub fn dmabuf(slot: &Slot<DumbBuffer>) -> Dmabuf {
        slot.userdata().get::<Attached>().expect("attached in next_buffer").dmabuf.clone()
    }

    /// Puts a drawn buffer on the screen at the next vblank.
    pub fn present(&mut self, slot: Slot<DumbBuffer>) -> Result<(), Box<dyn Error>> {
        let framebuffer = *slot.userdata().get::<Attached>().expect("attached").framebuffer.as_ref();
        let size = self.mode.size;
        let plane = PlaneState {
            handle: self.surface.plane(),
            config: Some(PlaneConfig {
                src: Rectangle::from_size((size.w as f64, size.h as f64).into()),
                dst: Rectangle::from_size((size.w, size.h).into()),
                transform: Transform::Normal,
                alpha: 1.0,
                damage_clips: None,
                fb: framebuffer,
                fence: None,
            }),
        };
        if self.mode_set {
            self.surface.page_flip([plane], true)?;
        } else {
            self.surface.commit([plane], true)?;
            self.mode_set = true;
        }
        self.pending = Some(slot);
        Ok(())
    }

    /// The pending frame reached the screen.
    pub fn shown(&mut self) {
        if let Some(slot) = self.pending.take() {
            self.swapchain.submitted(&slot);
            self.shown = Some(slot);
        }
    }

    pub fn pause(&mut self) {
        self.active = false;
    }

    /// Back from another session: the CRTC may hold anything, so the next
    /// frame sets the mode again and is drawn whole.
    pub fn resume(&mut self) {
        self.active = true;
        self.mode_set = false;
        self.pending = None;
        self.swapchain.reset_buffer_ages();
    }
}
