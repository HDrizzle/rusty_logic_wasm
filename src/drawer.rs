//! Uses external JS functions for drawing

use crate::prelude::*;
use rusty_logic::prelude::*;

#[wasm_bindgen]
extern "C" {
	fn js_draw_polyline(points: Vec<JSV2>, stroke: JSColor3, width: f32);
	fn js_draw_rect(start: JSV2, end: JSV2, inside_stroke: JSColor4, border_stroke: JSColor3, width: f32);
	fn js_draw_circle(center: JSV2, radius: f32, inside_stroke: JSColor4, border_stroke: JSColor3, width: f32);
	fn js_draw_arc(center: JSV2, radius: f32, start_deg: f32, end_deg: f32, stroke: JSColor3, width: f32);
	fn js_text(text: String, pos: JSV2, align: JSGenericAlign2, color: JSColor3, size: f32, vertical: bool);
	fn js_text_size(text: String, size: f32) -> JSV2;
}

pub struct JSDrawer(DrawData);

impl JSDrawer {
	pub fn new(data: DrawData) -> Self {
		Self(data)
	}
}

impl DrawInterface for JSDrawer {
	fn get_draw_data(&self) -> &DrawData {
		&self.0
	}
	fn draw_polyline(&self, points: Vec<V2>, stroke: [u8; 3]) {
		let draw_data = self.get_draw_data();
		js_draw_polyline(points.into_iter().map(|p| p.into()).collect(), stroke.into(), draw_data.grid_size * draw_data.styles.line_size_grid);
	}
	fn draw_rect(&self, start_grid: V2, end_grid: V2, inside_stroke: [u8; 4], border_stroke: [u8; 3]) {
		
	}
	fn draw_circle(&self, center: V2, radius: f32, stroke: [u8; 3]) {
		
	}
	fn draw_circle_filled(&self, center: V2, radius: f32, stroke: [u8; 3]) {
		
	}
	fn draw_arc(&self, center_grid: V2, radius_grid: f32, start_deg: f32, end_deg: f32, stroke: [u8; 3]) {
		
	}
	fn text(&self, text: String, pos: V2, align: GenericAlign2, color: [u8; 3], size_grid: f32, vertical: bool) {
		
	}
	fn text_size(&self, text: String, size_grid: f32) -> V2 {
		js_text_size(text, size_grid).to_v2()
	}
	fn add_grid_pos_and_direction(&self, offset_unrotated: IntV2, dir_: FourWayDir) -> Box<dyn DrawInterface> {
		Box::new(Self(self.0.add_grid_pos_and_direction(offset_unrotated, dir_)))
	}
}