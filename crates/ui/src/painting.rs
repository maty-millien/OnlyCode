mod text;

use std::{cell::RefCell, rc::Rc, sync::Arc, time::Duration};

use gpui::{
    AnyWindowHandle, App, Background, Bounds, DevicePixels, HeadlessAppContext, HeadlessAtlas,
    Hsla, Pixels, PlatformAtlas, PlatformHeadlessRenderer, Result, Rgba, Scene, Size, Window, px,
};
use image::RgbaImage;
use text::VisibleGlyphs;

const SCALE: f32 = 2.;

#[derive(Clone)]
pub struct Sprite {
    pub bounds: Bounds<Pixels>,
    pub color: Hsla,
    pub rotation: [[f32; 2]; 2],
}

#[derive(Clone, Default)]
pub struct Painting {
    pub quads: Vec<(Bounds<Pixels>, Background)>,
    pub paths: Vec<(Bounds<Pixels>, Background)>,
    pub sprites: Vec<Sprite>,
    pub image_count: usize,
}

struct Painter {
    painting: Rc<RefCell<Painting>>,
    atlas: Arc<HeadlessAtlas>,
}

pub struct PaintedApp {
    pub cx: HeadlessAppContext,
    painting: Rc<RefCell<Painting>>,
}

impl Painting {
    fn read(scene: &Scene) -> Self {
        let pixels = |bounds: Bounds<gpui::ScaledPixels>| bounds.map(|value| px(value.0 / SCALE));
        let mut paths = Vec::new();
        for path in &scene.paths {
            path.append_to(&mut paths, &mut Vec::new(), &mut Vec::new());
        }
        let quads = scene.quads.iter();
        let sprites = scene.monochrome_sprites.iter();
        Self {
            image_count: scene.polychrome_sprites.len(),
            quads: quads
                .map(|quad| (pixels(quad.bounds), quad.background))
                .collect(),
            paths: paths
                .iter()
                .map(|path| (pixels(path.bounds), path.color))
                .collect(),
            sprites: sprites
                .map(|sprite| Sprite {
                    bounds: pixels(sprite.bounds),
                    color: sprite.color,
                    rotation: sprite.transformation.rotation_scale,
                })
                .collect(),
        }
    }

    pub fn sprites_of(&self, color: Rgba) -> Vec<Sprite> {
        let sprites = self.sprites.iter().cloned();
        sprites
            .filter(|sprite| sprite.color == color.into())
            .collect()
    }
}

impl PlatformHeadlessRenderer for Painter {
    fn render_scene_to_image(&mut self, scene: &Scene, _: Size<DevicePixels>) -> Result<RgbaImage> {
        *self.painting.borrow_mut() = Painting::read(scene);
        Ok(RgbaImage::default())
    }

    fn render_scene(&mut self, _: &Scene, _: Size<DevicePixels>) -> Result<()> {
        Ok(())
    }

    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }
}

impl PaintedApp {
    pub fn new() -> Self {
        let painting = Rc::<RefCell<Painting>>::default();
        let shared = painting.clone();
        let cx =
            HeadlessAppContext::with_platform(Arc::new(VisibleGlyphs), Arc::new(()), move || {
                Ok(Some(Box::new(Painter {
                    painting: shared.clone(),
                    atlas: Arc::default(),
                })))
            });
        Self { cx, painting }
    }

    pub fn update<R>(
        &mut self,
        window: AnyWindowHandle,
        update: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> R {
        let result = self
            .cx
            .update_window(window, |_, window, cx| update(window, cx));
        self.cx.run_until_parked();
        result.unwrap()
    }

    pub fn paint(&mut self, window: AnyWindowHandle) -> Painting {
        for _ in 0..2 {
            self.cx.run_until_parked();
            self.cx.advance_clock(Duration::from_millis(200));
            self.update(window, |window, cx| window.simulate_next_frame(cx));
        }
        self.paint_now(window)
    }

    pub fn paint_now(&mut self, window: AnyWindowHandle) -> Painting {
        self.cx.capture_screenshot(window).unwrap();
        self.painting.borrow().clone()
    }
}
