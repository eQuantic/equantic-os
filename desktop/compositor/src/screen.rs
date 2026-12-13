//! The screen: one display driven through KMS, drawn with OpenGL ES.
//!
//! Mesa gives the compositor GBM (buffers the display can scan out) and EGL
//! with OpenGL ES (drawing into them). On a display no GPU driver claims,
//! Mesa's kms_swrast draws in software, so the same path runs everywhere.
//! Smithay's DrmCompositor keeps the swapchain, picks planes and flips; a
//! frame is in flight until its vblank, and only then can the next be queued.

use crate::state::State;
use smithay::{
    backend::{
        allocator::{
            Fourcc,
            gbm::{GbmAllocator, GbmBufferFlags, GbmDevice},
        },
        drm::{
            DrmDevice, DrmDeviceFd, DrmEvent, DrmNode, NodeType,
            compositor::{DrmCompositor, FrameFlags, PrimaryPlaneElement},
            exporter::gbm::GbmFramebufferExporter,
        },
        egl::{EGLContext, EGLDisplay},
        renderer::{
            Color32F,
            element::RenderElement,
            gles::{GlesRenderer, ffi},
        },
        session::{Session, libseat::LibSeatSession},
        udev::{all_gpus, primary_gpu},
    },
    output::{Mode, Output, OutputModeSource, PhysicalProperties, Subpixel},
    reexports::{
        calloop::LoopHandle,
        drm::control::{Device as ControlDevice, ModeTypeFlags, connector, crtc},
        rustix::fs::OFlags,
        wayland_server::DisplayHandle,
    },
    utils::{DeviceFd, Transform},
};
use std::{error::Error, ffi::CStr, path::PathBuf};

type Compositor = DrmCompositor<GbmAllocator<DrmDeviceFd>, GbmFramebufferExporter<DrmDeviceFd>, (), DrmDeviceFd>;

pub struct Screen {
    pub output: Output,
    pub renderer: GlesRenderer,
    /// e.g. "Virtual-1"
    pub connector_name: String,
    /// What draws: "gles:<GL_RENDERER>", e.g. "gles:softpipe".
    pub renderer_name: String,
    pub mode: Mode,
    /// The device clients should allocate their buffers on: the render
    /// node when there is one.
    pub node: DrmNode,
    compositor: Compositor,
    _device: DrmDevice,
    /// A frame is queued and its vblank has not come yet.
    in_flight: bool,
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
        let card = DrmNode::from_file(&fd)?;
        let node = card.node_with_type(NodeType::Render).and_then(Result::ok).unwrap_or(card);

        // The first connected display with a mode, its preferred mode, and a
        // CRTC that can drive it.
        let resources = fd.resource_handles()?;
        let (connector, drm_mode) = resources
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
        let surface = device.create_surface(crtc, drm_mode, &[connector.handle()])?;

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
        let mode = Mode::from(drm_mode);
        output.create_global::<State>(display);
        output.change_current_state(Some(mode), Some(Transform::Normal), None, Some((0, 0).into()));
        output.set_preferred(mode);

        // GBM on the display device, EGL on GBM, GLES on EGL.
        let gbm = GbmDevice::new(fd.clone())?;
        // Safety: the GBM device outlives the display; both live in Screen.
        let egl = unsafe { EGLDisplay::new(gbm.clone()) }.map_err(|e| format!("EGL: {e}"))?;
        let context = EGLContext::new(&egl).map_err(|e| format!("EGL context: {e}"))?;
        // Safety: the context is current only on this thread.
        let mut renderer = unsafe { GlesRenderer::new(context) }.map_err(|e| format!("OpenGL ES: {e}"))?;
        let gl_renderer = renderer
            .with_context(|gl| unsafe {
                let name = gl.GetString(ffi::RENDERER);
                if name.is_null() {
                    "unknown".to_string()
                } else {
                    CStr::from_ptr(name.cast()).to_string_lossy().into_owned()
                }
            })
            .unwrap_or_else(|_| "unknown".into());
        let renderer_name = format!("gles:{}", gl_renderer.split_whitespace().next().unwrap_or("unknown"));
        let render_formats = renderer.egl_context().dmabuf_render_formats().clone();

        let allocator = GbmAllocator::new(gbm.clone(), GbmBufferFlags::RENDERING | GbmBufferFlags::SCANOUT);
        let exporter = GbmFramebufferExporter::new(gbm.clone(), None);
        // No cursor plane: QEMU's screendump does not show virtio-gpu's
        // cursor plane, and a test that cannot see the pointer cannot prove
        // it. The pointer is drawn into the frame instead.
        let compositor = DrmCompositor::new(
            OutputModeSource::Auto(output.clone()),
            surface,
            None,
            allocator,
            exporter,
            [Fourcc::Xrgb8888, Fourcc::Argb8888],
            render_formats,
            device.cursor_size(),
            None::<GbmDevice<DrmDeviceFd>>,
        )
        .map_err(|e| format!("display output: {e}"))?;

        handle.insert_source(events, |event, _, state| match event {
            DrmEvent::VBlank(_) => state.frame_shown(),
            DrmEvent::Error(error) => tracing::error!("display: {error}"),
        })?;

        Ok(Screen {
            output,
            renderer,
            connector_name,
            renderer_name,
            mode,
            node,
            compositor,
            _device: device,
            in_flight: false,
            active: true,
        })
    }

    /// Whether a new frame can be drawn now: the session has the display and
    /// no frame is waiting for its vblank.
    pub fn can_draw(&self) -> bool {
        self.active && !self.in_flight
    }

    /// Draws `elements` (front to back) and queues the frame for the next
    /// vblank. Returns false when nothing changed and nothing was queued.
    pub fn draw<E>(&mut self, elements: &[E], clear: [f32; 4]) -> Result<bool, Box<dyn Error>>
    where
        E: RenderElement<GlesRenderer>,
    {
        let frame = self
            .compositor
            .render_frame(&mut self.renderer, elements, Color32F::from(clear), FrameFlags::DEFAULT)
            .map_err(|e| format!("render: {e}"))?;
        if frame.is_empty {
            return Ok(false);
        }
        // When KMS cannot wait for the frame's fence itself, wait for it here, as Smithay's own
        // DrmOutput does: virtio-gpu takes no IN_FENCE_FD, and a software renderer's writes carry no
        // fence the kernel could see. llvmpipe rasterises in threads, so a frame queued before they
        // finish reaches the screen with the regions they had not written yet.
        if frame.needs_sync() {
            if let PrimaryPlaneElement::Swapchain(element) = &frame.primary_element {
                if let Err(e) = element.sync.wait() {
                    tracing::warn!("waiting for the frame to be drawn: {e:?}");
                }
            }
        }
        self.compositor.queue_frame(()).map_err(|e| format!("queue: {e}"))?;
        self.in_flight = true;
        Ok(true)
    }

    /// The queued frame reached the screen.
    pub fn shown(&mut self) {
        if let Err(e) = self.compositor.frame_submitted() {
            tracing::warn!("frame submitted: {e}");
        }
        self.in_flight = false;
    }

    pub fn pause(&mut self) {
        self.active = false;
    }

    /// Back from another session: the CRTC may hold anything, so the next
    /// frame is drawn whole.
    pub fn resume(&mut self) {
        self.active = true;
        self.in_flight = false;
        if let Err(e) = self.compositor.reset_state() {
            tracing::warn!("display reset: {e}");
        }
        self.compositor.reset_buffers();
    }
}
