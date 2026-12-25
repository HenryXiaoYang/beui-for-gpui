use gpui::*;
use std::{borrow::Cow, sync::Arc};

type M = [[f32; 3]; 3];
fn mul(a: M, b: M) -> M { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) }
fn inv(m: M) -> M {
    let c = |a: usize, b: usize, c: usize, d: usize| m[a][c] * m[b][d] - m[a][d] * m[b][c];
    let det = m[0][0] * c(1, 2, 1, 2) - m[0][1] * c(1, 2, 0, 2) + m[0][2] * c(1, 2, 0, 1);
    let adj = [[c(1,2,1,2), -c(0,2,1,2), c(0,1,1,2)], [-c(1,2,0,2), c(0,2,0,2), -c(0,1,0,2)], [c(1,2,0,1), -c(0,2,0,1), c(0,1,0,1)]];
    adj.map(|r| r.map(|v| v / det))
}
fn shift(x: f32, y: f32) -> M { [[1., 0., x], [0., 1., y], [0., 0., 1.]] }

#[derive(Clone, Copy)]
struct Fx { m: M, opacity: f32, blur: f32, backdrop: f32, sat: f32, mask: f32, radius: f32 }
const ID: M = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
const FX: Fx = Fx { m: ID, opacity: 1., blur: 0., backdrop: 0., sat: 1., mask: 1., radius: 12. };

struct Effect { child: AnyElement, fx: Fx }
fn effect(fx: Fx, child: impl IntoElement) -> Effect { Effect { child: child.into_any_element(), fx } }
impl Element for Effect {
    type RequestLayoutState = (); type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) { (self.child.request_layout(w, cx), ()) }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), w: &mut Window, cx: &mut App) { self.child.prepaint(w, cx); }
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, cx: &mut App) {
        let k = w.scale_factor();
        let (x, y, bw, bh) = (f32::from(b.origin.x), f32::from(b.origin.y), f32::from(b.size.width), f32::from(b.size.height));
        let (cx0, cy0) = (x + bw / 2., y + bh / 2.);
        let css = mul(shift(cx0, cy0), mul(self.fx.m, shift(-cx0, -cy0)));
        let device = mul([[k, 0., 0.], [0., k, 0.], [0., 0., 1.]], mul(css, [[1. / k, 0., 0.], [0., 1. / k, 0.], [0., 0., 1.]]));
        let f = self.fx;
        let params = EffectParams { inverse: inv(device), opacity: f.opacity, blur: f.blur * k, backdrop_blur: f.backdrop * k, saturate: f.sat,
            rect: [x * k, y * k, bw * k, bh * k], radius: f.radius * k, mask_from: f.mask };
        // generous bounds so the draw order covers the transformed area
        let bounds = b.dilate(px(40.));
        let child = &mut self.child;
        w.paint_effect_layer(bounds, params, |w| child.paint(w, cx));
    }
}

struct Spaced { text: SharedString, size: f32, spacing: f32, lh: f32 }
fn t(s: &'static str) -> Spaced { Spaced { text: s.into(), size: 14., spacing: 0., lh: 20. } }
impl Element for Spaced {
    type RequestLayoutState = (); type PrepaintState = ();
    fn id(&self) -> Option<ElementId> { None }
    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> { None }
    fn request_layout(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, w: &mut Window, cx: &mut App) -> (LayoutId, ()) {
        let run = TextRun { len: self.text.len(), font: font("BeInter"), color: black(), background_color: None, underline: None, strikethrough: None };
        let line = w.text_system().shape_line(self.text.clone(), px(self.size), &[run], None);
        // Chromium lays text out in 1/64 px units
        let width = ((f32::from(line.width) + self.spacing * self.text.len() as f32) * 64.).ceil() / 64.;
        if std::env::var("W").is_ok() { println!("{} {}", self.text, width) }
        let mut s = Style::default(); s.size.width = px(width).into(); s.size.height = px(self.lh).into(); (w.request_layout(s, [], cx), ())
    }
    fn prepaint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, _: Bounds<Pixels>, _: &mut (), _: &mut Window, _: &mut App) {}
    fn paint(&mut self, _: Option<&GlobalElementId>, _: Option<&InspectorElementId>, b: Bounds<Pixels>, _: &mut (), _: &mut (), w: &mut Window, _: &mut App) {
        let run = TextRun { len: self.text.len(), font: font("BeInter"), color: black(), background_color: None, underline: None, strikethrough: None };
        let line = w.text_system().shape_line(self.text.clone(), px(self.size), &[run], None);
        let (a, d) = (f32::from(line.ascent).round(), f32::from(line.descent).round());
        let base = b.origin.y + px(((self.lh - a - d) / 2.).floor() + a);
        if std::env::var("W").is_ok() { println!("  origin {:?} {}", b.origin, self.text) }
        let dx: f32 = std::env::var("DX").ok().and_then(|v| v.parse().ok()).unwrap_or(0.);
        let dx = dx + if self.lh == 28. { 0. } else { let w = (f32::from(line.width) * 64.).ceil() / 64.; let c = f32::from(b.origin.x) + w / 2.; ((c / 100.).round() * 100. - w / 2.) - f32::from(b.origin.x) };
        let mut n = 0.;
        for run in &line.runs { for g in &run.glyphs {
            w.paint_glyph(point(b.origin.x + px(dx) + g.position.x + px(n * self.spacing), base), run.font_id, g.id, px(self.size), black()).unwrap(); n += 1.;
        } }
    }
}

fn card() -> Div {
    div().w(px(160.)).h(px(80.)).rounded(px(12.)).bg(rgb(0xf5f5f5)).border_1().border_color(rgb(0xd4d4d4)).flex().items_center().justify_center().child(t("Continue"))
}
struct Root;
impl Render for Root {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (s, c) = 6f32.to_radians().sin_cos();
        let (sy, cy) = 25f32.to_radians().sin_cos();
        let (sx, cxx) = 10f32.to_radians().sin_cos();
        // rotateY(25) * rotateX(10) with perspective 600, z = 0 plane
        let r = [[cy, sy * sx], [0., cxx], [-sy, cy * sx]];
        let d3 = [[r[0][0], r[0][1], 0.], [r[1][0], r[1][1], 0.], [-r[2][0] / 600., -r[2][1] / 600., 1.]];
        let mut shadow = BoxShadow::new(px(0.), px(4.), hsla(0., 0., 0., 0.2)); shadow = shadow.blur_radius(px(6.)); // CSS 12px = sigma 6
        let stripes = || div().absolute().size_full().flex().children((0..8).map(|i| div().w(px(25.)).h_full().bg(rgb(if i % 2 == 0 { 0xe11d48 } else { 0x2563eb }))));
        let glass = div().w(px(160.)).h(px(80.)).rounded(px(12.)).bg(rgba(0xffffff8c));
        let tiles: Vec<AnyElement> = vec![
            card().shadow(vec![shadow]).into_any_element(),
            div().child(t("Continue with email")).into_any_element(),
            div().w(px(170.)).child(Spaced { text: "Continue with email".into(), size: 20., spacing: -0.5, lh: 28. }).into_any_element(),
            effect(Fx { m: [[0.97, 0., 0.], [0., 0.97, 0.], [0., 0., 1.]], ..FX }, card()).into_any_element(),
            effect(Fx { m: [[c, -s, 0.], [s, c, 0.], [0., 0., 1.]], ..FX }, card()).into_any_element(),
            effect(Fx { blur: 4., ..FX }, card()).into_any_element(),
            div().size_full().relative().flex().items_center().justify_center().child(stripes()).child(effect(Fx { backdrop: 20., sat: 1.6, ..FX }, glass)).into_any_element(),
            effect(Fx { m: d3, ..FX }, card()).into_any_element(),
            effect(Fx { mask: 0.6, ..FX }, card().bg(rgb(0x171717))).into_any_element(),
            effect(Fx { opacity: 0.5, ..FX }, card().child(div().absolute().w(px(60.)).h(px(60.)).bg(rgb(0x2563eb))).relative()).into_any_element(),
        ];
        div().size_full().bg(white()).flex().flex_wrap().font_family("BeInter").text_size(px(14.)).line_height(px(20.)).text_color(black())
            .children(tiles.into_iter().map(|t| div().w(px(200.)).h(px(120.)).flex().items_center().justify_center().overflow_hidden().child(t)))
    }
}
fn main() -> anyhow::Result<()> {
    let text = Arc::new(gpui_renderer_wgpu::CosmicTextSystem::new_without_system_fonts("BeInter"));
    text.add_fonts(vec![Cow::Owned(std::fs::read("../BeInter.ttf")?)])?;
    let mut cx = HeadlessAppContext::with_platform(text, Arc::new(()), || Ok(Some(Box::new(gpui_renderer_wgpu::WgpuHeadlessRenderer::new()?))));
    let w = cx.open_window(size(px(1000.), px(240.)), |_, cx| cx.new(|_| Root))?;
    cx.simulate_window_scale_factor_change(w.into(), 2.0);
    cx.run_until_parked();
    cx.capture_screenshot(w.into())?.save("../out/gpui.png")?;
    Ok(())
}
