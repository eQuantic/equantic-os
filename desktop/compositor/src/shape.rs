//! A framed window's shape on the screen: its rounded corners, the edge that follows them, the cut of
//! its content to them, and the shadow it casts. All of it is drawn by shaders, in the frame, through
//! what Smithay offers for drawing of one's own: pixel shader elements, and a texture shader put in
//! place of the default one while a window's surfaces are drawn.

use eqos_chrome::elevation::Elevation;
use smithay::{
    backend::renderer::{
        Frame,
        element::{
            Element, Id, Kind, RenderElement, UnderlyingStorage, surface::WaylandSurfaceRenderElement,
        },
        gles::{
            GlesError, GlesFrame, GlesPixelProgram, GlesRenderer, GlesTexProgram, Uniform, UniformName,
            UniformType, element::PixelShaderElement,
        },
        utils::{CommitCounter, DamageSet, OpaqueRegions},
    },
    utils::{Buffer, Logical, Physical, Point, Rectangle, Scale, Transform},
};

const SHAPE: &str = include_str!("shaders/shape.glsl");
const SHADOW: &str = include_str!("shaders/shadow.frag");
const EDGE: &str = include_str!("shaders/edge.frag");
const CLIP: &str = include_str!("shaders/clip.frag");

/// The shaders, compiled once, when the compositor starts: one that does not compile stops it.
pub struct Shaders {
    shadow: GlesPixelProgram,
    edge: GlesPixelProgram,
    clip: GlesTexProgram,
}

impl Shaders {
    pub fn compile(renderer: &mut GlesRenderer) -> Result<Self, GlesError> {
        let float = |name| UniformName::new(name, UniformType::_1f);
        let vec4 = |name| UniformName::new(name, UniformType::_4f);
        let shadow = renderer.compile_custom_pixel_shader(format!("{SHAPE}\n{SHADOW}"), &[
            vec4("window"),
            float("radius"),
            float("offset"),
            float("sigma"),
            float("opacity"),
        ])?;
        let edge = renderer.compile_custom_pixel_shader(format!("{SHAPE}\n{EDGE}"), &[
            vec4("window"),
            float("radius"),
            float("width"),
            vec4("colour"),
        ])?;
        let clip = renderer.compile_custom_texture_shader(CLIP.replace("//_SHAPE_", SHAPE), &[
            vec4("clip"),
            float("radius"),
        ])?;
        Ok(Shaders { shadow, edge, clip })
    }
}

/// What a window's edge or shadow is drawn from, kept to tell when it changed.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Edge { window: [f32; 4], radius: f32, width: f32, colour: [f32; 4] },
    Shadow { window: [f32; 4], radius: f32, elevation: Elevation },
}

impl Look {
    fn uniforms(&self) -> Vec<Uniform<'static>> {
        match *self {
            Look::Edge { window, radius, width, colour } => vec![
                Uniform::new("window", window),
                Uniform::new("radius", radius),
                Uniform::new("width", width),
                Uniform::new("colour", colour),
            ],
            Look::Shadow { window, radius, elevation } => vec![
                Uniform::new("window", window),
                Uniform::new("radius", radius),
                Uniform::new("offset", elevation.offset),
                Uniform::new("sigma", elevation.sigma()),
                Uniform::new("opacity", elevation.opacity),
            ],
        }
    }
}

/// One pixel shader element, kept from frame to frame: the same element, with the same id, is
/// drawn again only where it changed.
pub struct Painted {
    element: PixelShaderElement,
    look: Look,
}

impl Painted {
    fn new(program: &GlesPixelProgram, area: Rectangle<i32, Logical>, look: Look) -> Self {
        let element = PixelShaderElement::new(program.clone(), area, None, 1.0, look.uniforms(), Kind::Unspecified);
        Painted { element, look }
    }

    fn update(&mut self, area: Rectangle<i32, Logical>, look: Look) {
        self.element.resize(area, None);
        if self.look != look {
            self.element.update_uniforms(look.uniforms());
            self.look = look;
        }
    }

    pub fn element(&self) -> &PixelShaderElement {
        &self.element
    }
}

/// A rectangle as the shaders take it: x, y, width, height.
fn rect(r: Rectangle<i32, Logical>) -> [f32; 4] {
    [r.loc.x as f32, r.loc.y as f32, r.size.w as f32, r.size.h as f32]
}

/// The edge of a window whose shape is `outer`, below its bar of height `bar`: drawn over the sides
/// and the bottom, `width` wide, in `colour` (premultiplied).
pub fn edge(
    slot: &mut Option<Painted>,
    shaders: &Shaders,
    outer: Rectangle<i32, Logical>,
    bar: i32,
    radius: i32,
    width: i32,
    colour: [f32; 4],
) {
    let area = Rectangle::new((outer.loc.x, outer.loc.y + bar).into(), (outer.size.w, outer.size.h - bar).into());
    ring(slot, shaders, area, outer, radius, width, colour);
}

/// A ring `width` wide just inside the rounded rectangle `shape` (with corners of `radius`), drawn
/// only within `area`, in `colour` (premultiplied). Both are on the screen.
pub fn ring(
    slot: &mut Option<Painted>,
    shaders: &Shaders,
    area: Rectangle<i32, Logical>,
    shape: Rectangle<i32, Logical>,
    radius: i32,
    width: i32,
    colour: [f32; 4],
) {
    let window = Rectangle::new(shape.loc - area.loc, shape.size);
    let look = Look::Edge { window: rect(window), radius: radius as f32, width: width as f32, colour };
    match slot {
        Some(painted) => painted.update(area, look),
        None => *slot = Some(Painted::new(&shaders.edge, area, look)),
    }
}

/// The shadow of a window whose shape is `outer`, at `elevation`.
pub fn shadow(
    slot: &mut Option<Painted>,
    shaders: &Shaders,
    outer: Rectangle<i32, Logical>,
    radius: i32,
    elevation: Elevation,
) {
    let [x, y, w, h] = elevation.bounds([outer.loc.x, outer.loc.y, outer.size.w, outer.size.h]);
    let area = Rectangle::new((x, y).into(), (w, h).into());
    let window = Rectangle::new(outer.loc - area.loc, outer.size);
    let look = Look::Shadow { window: rect(window), radius: radius as f32, elevation };
    match slot {
        Some(painted) => painted.update(area, look),
        None => *slot = Some(Painted::new(&shaders.shadow, area, look)),
    }
}

/// A client's surface, cut to its window's rounded shape: the rectangle `clip`, in the frame's
/// pixels, with corners of `radius`.
pub struct Clipped {
    inner: WaylandSurfaceRenderElement<GlesRenderer>,
    program: GlesTexProgram,
    clip: Rectangle<i32, Physical>,
    radius: i32,
}

impl Clipped {
    pub fn new(
        inner: WaylandSurfaceRenderElement<GlesRenderer>,
        shaders: &Shaders,
        clip: Rectangle<i32, Physical>,
        radius: i32,
    ) -> Self {
        Clipped { inner, program: shaders.clip.clone(), clip, radius }
    }

    /// The squares the corners are cut from, where the surface is not opaque any more. All four:
    /// the clip may start above the content, and then its top corners cut nothing, but a square
    /// too many only costs drawing what is under it.
    fn corners(&self) -> [Rectangle<i32, Physical>; 4] {
        let Rectangle { loc, size } = self.clip;
        let r = self.radius;
        let (left, right, top, bottom) = (loc.x, loc.x + size.w - r, loc.y, loc.y + size.h - r);
        [(left, top), (right, top), (left, bottom), (right, bottom)].map(|(x, y)| Rectangle::new((x, y).into(), (r, r).into()))
    }
}

impl Element for Clipped {
    fn id(&self) -> &Id {
        self.inner.id()
    }

    fn current_commit(&self) -> CommitCounter {
        self.inner.current_commit()
    }

    fn location(&self, scale: Scale<f64>) -> Point<i32, Physical> {
        self.inner.location(scale)
    }

    fn src(&self) -> Rectangle<f64, Buffer> {
        self.inner.src()
    }

    fn transform(&self) -> Transform {
        self.inner.transform()
    }

    fn geometry(&self, scale: Scale<f64>) -> Rectangle<i32, Physical> {
        self.inner.geometry(scale)
    }

    fn damage_since(&self, scale: Scale<f64>, commit: Option<CommitCounter>) -> DamageSet<i32, Physical> {
        self.inner.damage_since(scale, commit)
    }

    /// The surface's own opaque regions, less what the cut takes: the corners, and whatever lies
    /// outside the clip. Drawn as opaque, a cut pixel would be drawn black.
    fn opaque_regions(&self, scale: Scale<f64>) -> OpaqueRegions<i32, Physical> {
        let geometry = self.inner.geometry(scale);
        let local = |r: Rectangle<i32, Physical>| Rectangle::new(r.loc - geometry.loc, r.size);
        let clip = local(self.clip);
        let corners = self.corners().map(local);
        self.inner
            .opaque_regions(scale)
            .into_iter()
            .filter_map(|region| region.intersection(clip))
            .flat_map(|region| region.subtract_rects(corners))
            .collect()
    }

    fn alpha(&self) -> f32 {
        self.inner.alpha()
    }

    fn kind(&self) -> Kind {
        self.inner.kind()
    }
}

impl RenderElement<GlesRenderer> for Clipped {
    fn draw(
        &self,
        frame: &mut GlesFrame<'_, '_>,
        src: Rectangle<f64, Buffer>,
        dst: Rectangle<i32, Physical>,
        damage: &[Rectangle<i32, Physical>],
        opaque_regions: &[Rectangle<i32, Physical>],
    ) -> Result<(), GlesError> {
        // The shader reads where a pixel is in the frame, which is where it is on the output only
        // when the output is drawn untransformed: otherwise, uncut rather than cut in the wrong place.
        if frame.transformation() != Transform::Normal {
            return self.inner.draw(frame, src, dst, damage, opaque_regions);
        }
        // The cut is where the surface is drawn in this frame: on the screen, `dst` is where the
        // surface is, but the glass draws what is behind it again offscreen, moved by its region's
        // origin, and the cut moves with it.
        let moved = dst.loc - self.inner.geometry(Scale::from(1.0)).loc;
        let Rectangle { loc, size } = self.clip;
        let loc = loc + moved;
        let clip = [loc.x as f32, loc.y as f32, size.w as f32, size.h as f32];
        frame.override_default_tex_program(self.program.clone(), vec![
            Uniform::new("clip", clip),
            Uniform::new("radius", self.radius as f32),
        ]);
        let drawn = self.inner.draw(frame, src, dst, damage, opaque_regions);
        frame.clear_tex_program_override();
        drawn
    }

    /// None: a buffer put straight on a plane would skip the cut.
    fn underlying_storage(&self, _renderer: &mut GlesRenderer) -> Option<UnderlyingStorage<'_>> {
        None
    }
}
