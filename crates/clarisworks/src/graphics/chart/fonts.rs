//! Chart texts name their font through a style lookup id (as cells do); after the style
//! zone is read, each one gets the character style that id leads to.

use super::{Chart, ChartText};
use crate::graphics::{GraphicsZone, ObjectKind};
use crate::style::Styles;

/// Fills the `font` of every chart text in `zones` from `styles` (left `None` when the
/// lookup id, its style or the character style is missing).
pub fn resolve_chart_fonts(zones: &mut [GraphicsZone], styles: &Styles) {
    let charts = zones
        .iter_mut()
        .flat_map(|zone| zone.objects.iter_mut())
        .filter_map(|object| match &mut object.kind {
            ObjectKind::Chart(Some(chart)) => Some(chart),
            _ => None,
        });
    for chart in charts {
        for text in texts(chart) {
            text.font = styles
                .sheet
                .style(text.style_id)
                .and_then(|style| usize::try_from(style.char_style_id).ok())
                .and_then(|id| styles.character_fonts.get(id))
                .copied();
        }
    }
}

fn texts(chart: &mut Chart) -> impl Iterator<Item = &mut ChartText> {
    let records = chart.series.iter_mut().chain(chart.legend.as_mut());
    [
        &mut chart.title_text,
        &mut chart.x_axis.text,
        &mut chart.y_axis.text,
    ]
    .into_iter()
    .chain(records.map(|record| &mut record.text))
}
