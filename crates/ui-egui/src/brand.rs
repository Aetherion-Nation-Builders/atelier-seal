//! The Atelier mark and wordmarks, drawn from the SVGs in `assets/brand/` (Atelier's own artwork,
//! rows in `ATTRIBUTION.toml`). The pictures come from the framework's SVG source, which bounds the
//! decode and draws nothing for bytes it cannot read.

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const MARK: &[u8] = include_bytes!("../../../assets/brand/atelier-mark.svg");

/// The square Atelier mark at `size`.
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("Atelier".to_string(), MARK).extent(size).show(ui);
}
