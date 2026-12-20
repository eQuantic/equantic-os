//! eQuantic Glass under the shell's surfaces (the top bar, the dock and its label, the snap assist's
//! card): what lies behind each one, blurred and saturated, drawn under its picture, which holds the
//! glass's fill and rim (eqos-chrome's `glass`).
//!
//! Smithay 0.7 gives an element no way to read what was drawn behind it, so the backdrop is drawn
//! again, offscreen. Before each frame, the elements behind a surface are drawn into a texture of the
//! surface's region (the surface and the blur's reach around it) by a damage tracker of its own,
//! which says whether anything there changed. Only then is the backdrop blurred again: halved three
//! times, each halving a 2x2 average, blurred by a Gaussian in two passes at an eighth of its size,
//! and drawn back under the surface at full size by a `GlassElement`, saturated and cut to the
//! surface's shape. The element's commit moves with each new blur, so a frame redraws the surface's
//! glass when what is behind it changed, and only then.

use eqos_chrome::glass::{self, Material};
use smithay::{
    backend::{
        allocator::Fourcc,
        renderer::{
            Bind, Color32F, Frame, Offscreen, Renderer, Texture,
            damage::OutputDamageTracker,
            element::{
                Element, Id, Kind, RenderElement, UnderlyingStorage,
                utils::{Relocate, RelocateRenderElement},
            },
            gles::{GlesError, GlesFrame, GlesRenderer, GlesTexProgram, GlesTexture, Uniform, UniformName, UniformType, ffi},
            utils::CommitCounter,
        },
    },
    utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Size, Transform},
};
use std::{collections::HashMap, error::Error};

const SHAPE: &str = include_str!("shaders/shape.glsl");
const BLUR: &str = include_str!("shaders/blur.frag");
const GLASS: &str = include_str!("shaders/glass.frag");

/// A surface on glass: which one (its backdrop is kept between frames under this name), where it
/// is, its corners' radius, and its material.
pub struct Pane {
    pub name: &'static str,
    pub rect: Rectangle<i32, Logical>,
    pub radius: f32,
    pub material: Material,
}

/// The glass's shaders, and each surface's backdrop.
pub struct Glass {
    blur: GlesTexProgram,
    finish: GlesTexProgram,
    backdrops: HashMap<&'static str, Backdrop>,
}

/// What is behind one surface: its region, the tracker that draws it, the textures it is drawn and
/// blurred in, and the commit of the glass drawn from it.
struct Backdrop {
    region: Rectangle<i32, Physical>,
    tracker: OutputDamageTracker,
    /// The backdrop at full size, then halved `HALVINGS` times; the last one ends up blurred.
    levels: Vec<GlesTexture>,
    /// The blur's first pass, across, at the reduced size.
    across: GlesTexture,
    /// Whether the first texture holds a drawing the tracker can draw over.
    drawn: bool,
    id: Id,
    commit: CommitCounter,
}

impl Glass {
    /// Compiles the shaders. Where they do not compile, the shell keeps its solid fallback.
    pub fn compile(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        let blur = renderer.compile_custom_texture_shader(BLUR.replace("//_SHAPE_", SHAPE), &[
            UniformName::new("direction", UniformType::_2f),
            UniformName::new("sigma", UniformType::_1f),
            UniformName::new("bounds", UniformType::_4f),
        ])?;
        let finish = renderer.compile_custom_texture_shader(GLASS.replace("//_SHAPE_", SHAPE), &[
            UniformName::new("saturation", UniformType::_1f),
            UniformName::new("clip", UniformType::_4f),
            UniformName::new("radius", UniformType::_1f),
        ])?;
        Ok(Glass { blur, finish, backdrops: HashMap::new() })
    }

    /// The glass under `pane`, from what is drawn `behind` it (front to back, as a frame's elements
    /// are) over `clear`.
    pub fn element<E: RenderElement<GlesRenderer>>(
        &mut self,
        renderer: &mut GlesRenderer,
        pane: &Pane,
        behind: &[E],
        clear: [f32; 4],
    ) -> Result<GlassElement, Box<dyn Error>> {
        let rect = pane.rect.to_physical(1);
        let margin = pane.material.margin();
        let scale = glass::SCALE;
        let round_up = |v: i32| (v + scale - 1) / scale * scale;
        let region = Rectangle::new(
            rect.loc - Point::from((margin, margin)),
            (round_up(rect.size.w + 2 * margin), round_up(rect.size.h + 2 * margin)).into(),
        );
        if self.backdrops.get(pane.name).is_none_or(|b| b.region != region) {
            self.backdrops.insert(pane.name, Backdrop::new(renderer, region)?);
        }
        let backdrop = self.backdrops.get_mut(pane.name).expect("inserted above");

        // What is behind, drawn where it falls in the region.
        let offset = Point::<i32, Physical>::from((-region.loc.x, -region.loc.y));
        let relocated: Vec<_> =
            behind.iter().map(|e| RelocateRenderElement::from_element(e, offset, Relocate::Relative)).collect();
        let age = usize::from(backdrop.drawn);
        let changed = {
            let mut target = renderer.bind(&mut backdrop.levels[0])?;
            let drawn = backdrop.tracker.render_output(renderer, &mut target, age, &relocated, clear)?;
            drawn.damage.is_some_and(|d| !d.is_empty())
        };
        if changed || !backdrop.drawn {
            backdrop.blur(renderer, &self.blur, &pane.material)?;
            backdrop.commit.increment();
        }
        backdrop.drawn = true;

        let reduced = |v: i32| f64::from(v) / f64::from(scale);
        let src = Rectangle::new(
            (reduced(margin), reduced(margin)).into(),
            (reduced(rect.size.w), reduced(rect.size.h)).into(),
        );
        Ok(GlassElement {
            id: backdrop.id.clone(),
            commit: backdrop.commit,
            texture: backdrop.levels[glass::HALVINGS as usize].clone(),
            src,
            rect,
            program: self.finish.clone(),
            saturation: pane.material.saturation,
            radius: pane.radius,
        })
    }

    /// Lets go of the backdrops of surfaces not drawn now (a label no longer shown, a card closed),
    /// and their textures.
    pub fn keep_only(&mut self, names: &[&'static str]) {
        self.backdrops.retain(|name, _| names.contains(name));
    }
}

impl Backdrop {
    fn new(renderer: &mut GlesRenderer, region: Rectangle<i32, Physical>) -> Result<Self, GlesError> {
        let mut levels = Vec::new();
        for halved in 0..=glass::HALVINGS {
            let size = (region.size.w >> halved, region.size.h >> halved);
            levels.push(texture(renderer, size.into())?);
        }
        let across = texture(renderer, levels[glass::HALVINGS as usize].size())?;
        Ok(Backdrop {
            region,
            tracker: OutputDamageTracker::new(region.size, 1.0, Transform::Normal),
            levels,
            across,
            drawn: false,
            id: Id::new(),
            commit: CommitCounter::default(),
        })
    }

    /// Halves the backdrop down to its reduced size, then blurs it there, across and then down.
    fn blur(&mut self, renderer: &mut GlesRenderer, program: &GlesTexProgram, material: &Material) -> Result<(), GlesError> {
        for i in 1..self.levels.len() {
            let (done, rest) = self.levels.split_at_mut(i);
            pass(renderer, &done[i - 1], &mut rest[0], None, &[])?;
        }
        let last = self.levels.len() - 1;
        let size = self.across.size();
        let (w, h) = (f64::from(size.w) as f32, f64::from(size.h) as f32);
        let bounds = [0.5 / w, 0.5 / h, 1.0 - 0.5 / w, 1.0 - 0.5 / h];
        let sigma = material.reduced_blur();
        let uniforms = |direction: [f32; 2]| {
            vec![Uniform::new("direction", direction), Uniform::new("sigma", sigma), Uniform::new("bounds", bounds)]
        };
        pass(renderer, &self.levels[last], &mut self.across, Some(program), &uniforms([1.0 / w, 0.0]))?;
        pass(renderer, &self.across, &mut self.levels[last], Some(program), &uniforms([0.0, 1.0 / h]))
    }
}

/// An offscreen texture of `size`, which reads past its edges take its outermost pixels: Smithay
/// leaves an offscreen texture at GL's default wrap, which an OpenGL ES 2 driver may refuse for a
/// size that is not a power of two.
fn texture(renderer: &mut GlesRenderer, size: Size<i32, Buffer>) -> Result<GlesTexture, GlesError> {
    let texture: GlesTexture = Offscreen::<GlesTexture>::create_buffer(renderer, Fourcc::Abgr8888, size)?;
    let id = texture.tex_id();
    renderer.with_context(|gl| unsafe {
        gl.BindTexture(ffi::TEXTURE_2D, id);
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_S, ffi::CLAMP_TO_EDGE as i32);
        gl.TexParameteri(ffi::TEXTURE_2D, ffi::TEXTURE_WRAP_T, ffi::CLAMP_TO_EDGE as i32);
        gl.BindTexture(ffi::TEXTURE_2D, 0);
    })?;
    Ok(texture)
}

/// Draws all of `from` over all of `to`, with `program` or Smithay's own.
fn pass(
    renderer: &mut GlesRenderer,
    from: &GlesTexture,
    to: &mut GlesTexture,
    program: Option<&GlesTexProgram>,
    uniforms: &[Uniform<'_>],
) -> Result<(), GlesError> {
    let (src, dst) = (from.size(), to.size());
    let dst = Rectangle::<i32, Physical>::from_size((dst.w, dst.h).into());
    let mut target = renderer.bind(to)?;
    let mut frame = renderer.render(&mut target, dst.size, Transform::Normal)?;
    frame.clear(Color32F::new(0.0, 0.0, 0.0, 0.0), &[dst])?;
    let src = Rectangle::from_size((f64::from(src.w), f64::from(src.h)).into());
    frame.render_texture_from_to(from, src, dst, &[dst], &[], Transform::Normal, 1.0, program, uniforms)?;
    frame.finish()?;
    Ok(())
}

/// A surface's glass in a frame: its blurred backdrop, drawn back at the surface's size, saturated
/// and cut to its shape.
pub struct GlassElement {
    id: Id,
    commit: CommitCounter,
    texture: GlesTexture,
    /// Where the surface is in the reduced backdrop, in its pixels.
    src: Rectangle<f64, Buffer>,
    rect: Rectangle<i32, Physical>,
    program: GlesTexProgram,
    saturation: f32,
    radius: f32,
}

impl Element for GlassElement {
    fn id(&self) -> &Id {
        &self.id
    }

    fn current_commit(&self) -> CommitCounter {
        self.commit
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.src
    }

    fn geometry(&self, _scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.rect
    }

    fn kind(&self) -> Kind {
        Kind::Unspecified
    }
}

impl RenderElement<GlesRenderer> for GlassElement {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        _opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        // The cut reads where a pixel is in the frame, which is where it is on the output only when
        // the output is drawn untransformed, as the compositor's one output is.
        let clip = [dst.loc.x as f32, dst.loc.y as f32, dst.size.w as f32, dst.size.h as f32];
        let uniforms = [
            Uniform::new("saturation", self.saturation),
            Uniform::new("clip", clip),
            Uniform::new("radius", self.radius),
        ];
        frame.render_texture_from_to(&self.texture, src, dst, damage, &[], Transform::Normal, 1.0, Some(&self.program), &uniforms)
    }

    /// None: the glass is drawn, never put on a plane.
    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}
