use crate::theme::{DensityMetrics, Palette};
use crate::widgets::{ButtonKind, styled_button};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, RichText, Sense, Stroke,
    StrokeKind, Ui, Vec2, WidgetInfo, WidgetType,
};

#[derive(Clone, Copy)]
pub enum ChartState<'a> {
    Ready,
    Empty(&'a str),
    Error(&'a str),
}

pub struct LineSeries<'a> {
    pub name: &'a str,
    pub values: &'a [f64],
    pub color: Color32,
}

fn fmt_thousands(value: f64) -> String {
    let rounded = value.round();
    let number = rounded as i64;
    let digits = number.abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    if number < 0 {
        format!("-{out}")
    } else {
        out
    }
}

fn nice_step(raw: f64) -> f64 {
    let raw = raw.max(1e-9);
    let exponent = raw.log10().floor();
    let fraction = raw / 10f64.powf(exponent);
    let nice = if fraction <= 1.0 {
        1.0
    } else if fraction <= 2.0 {
        2.0
    } else if fraction <= 2.5 {
        2.5
    } else if fraction <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * 10f64.powf(exponent)
}

fn nice_ticks(data_min: f64, data_max: f64, target_steps: usize) -> (f64, f64, Vec<f64>) {
    let (lo, mut hi) = (data_min, data_max);
    if (hi - lo).abs() < 1e-9 {
        hi = lo + 1.0;
    }
    let step = nice_step((hi - lo) / target_steps.max(2) as f64);
    let axis_min = (lo / step).floor() * step;
    let axis_max = (hi / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut value = axis_min;
    let mut guard = 0;
    while value <= axis_max + step * 0.5 && guard < 24 {
        ticks.push(value);
        value += step;
        guard += 1;
    }
    (axis_min, axis_max, ticks)
}

fn zero_ticks(data_max: f64, target_steps: usize) -> (f64, Vec<f64>) {
    let max = data_max.max(1.0);
    let step = nice_step(max / target_steps.max(1) as f64);
    let axis_max = (max / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut value = 0.0;
    let mut guard = 0;
    while value <= axis_max + step * 0.5 && guard < 24 {
        ticks.push(value);
        value += step;
        guard += 1;
    }
    (axis_max, ticks)
}

fn legend_item(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    name: &str,
    color: Color32,
    active: bool,
    interactive: bool,
) -> Response {
    let enabled = ui.is_enabled();
    let checkbox_like = interactive;
    let interactive = interactive && enabled;
    let font = FontId::proportional(m.caption_size);
    let text_color = if !enabled {
        p.text_disabled
    } else if active {
        p.text_primary
    } else {
        p.text_muted
    };
    let galley = ui
        .painter()
        .layout_no_wrap(name.to_owned(), font, text_color);
    let width = 8.0 + 6.0 + galley.size().x + 8.0;
    let height = 22.0;
    let sense = if interactive {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    if ui.is_rect_visible(rect) {
        let swatch = Rect::from_min_size(
            Pos2::new(rect.left() + 2.0, rect.center().y - 4.0),
            Vec2::splat(8.0),
        );
        let painter = ui.painter();
        if active && enabled {
            painter.rect_filled(swatch, CornerRadius::ZERO, color);
        } else {
            painter.rect_stroke(
                swatch,
                CornerRadius::ZERO,
                Stroke::new(
                    1.0,
                    if enabled {
                        p.border_control
                    } else {
                        p.border_subtle
                    },
                ),
                StrokeKind::Inside,
            );
        }
        let text_pos = Pos2::new(rect.left() + 16.0, rect.center().y - galley.size().y * 0.5);
        painter.galley(text_pos, galley, text_color);
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                CornerRadius::ZERO,
                Stroke::new(2.0, p.focus_ring),
                StrokeKind::Outside,
            );
        }
    }
    if checkbox_like {
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::Checkbox, enabled, active, name)
        });
    }
    if interactive {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
}

fn draw_tooltip(
    painter: &egui::Painter,
    p: Palette,
    m: DensityMetrics,
    bounds: Rect,
    anchor: Pos2,
    title: &str,
    rows: &[(Color32, String)],
) {
    let title_font = FontId::proportional(m.caption_size);
    let row_font = FontId::proportional(m.caption_size);
    let title_galley =
        painter.layout_no_wrap(title.to_owned(), title_font, p.text_primary);
    let row_galleys: Vec<_> = rows
        .iter()
        .map(|(_, text)| {
            painter.layout_no_wrap(text.clone(), row_font.clone(), p.text_primary)
        })
        .collect();
    let pad = 8.0;
    let swatch = 8.0;
    let gap = 6.0;
    let line_height = 18.0;
    let mut content_width = title_galley.size().x;
    for galley in &row_galleys {
        content_width = content_width.max(swatch + gap + galley.size().x);
    }
    let width = content_width + pad * 2.0;
    let height = pad * 2.0 + line_height * (1 + rows.len()) as f32;
    let mut pos = Pos2::new(anchor.x + 12.0, anchor.y - height * 0.5);
    if pos.x + width > bounds.right() - 2.0 {
        pos.x = anchor.x - 12.0 - width;
    }
    pos.x = pos.x.clamp(bounds.left() + 2.0, (bounds.right() - width - 2.0).max(bounds.left() + 2.0));
    pos.y = pos.y.clamp(bounds.top() + 2.0, (bounds.bottom() - height - 2.0).max(bounds.top() + 2.0));
    let box_rect = Rect::from_min_size(pos, Vec2::new(width, height));
    painter.rect(
        box_rect,
        CornerRadius::ZERO,
        p.bg_surface,
        Stroke::new(1.0, p.border_control),
        StrokeKind::Inside,
    );
    painter.galley(
        pos2(pos.x + pad, pos.y + pad),
        title_galley,
        p.text_primary,
    );
    for (i, ((color, _), galley)) in rows.iter().zip(row_galleys.into_iter()).enumerate() {
        let row_top = pos.y + pad + line_height * (i + 1) as f32;
        let swatch_rect = Rect::from_min_size(
            pos2(pos.x + pad, row_top + (line_height - swatch) * 0.5),
            Vec2::splat(swatch),
        );
        painter.rect_filled(swatch_rect, CornerRadius::ZERO, *color);
        painter.galley(
            pos2(pos.x + pad + swatch + gap, row_top),
            galley,
            p.text_primary,
        );
    }
}

fn pos2(x: f32, y: f32) -> Pos2 {
    Pos2::new(x, y)
}

fn state_placeholder(ui: &mut Ui, p: Palette, m: DensityMetrics, state: ChartState<'_>) -> bool {
    let mut retry = false;
    let (title, desc, is_error) = match state {
        ChartState::Empty(desc) => ("暂无数据", desc, false),
        ChartState::Error(desc) => ("[错误] 图表数据加载失败", desc, true),
        ChartState::Ready => return false,
    };
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 224.0),
        egui::Layout::top_down(egui::Align::Center),
        |ui| {
            ui.add_space(78.0);
            ui.label(
                RichText::new(title)
                    .size(m.body_size)
                    .color(p.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new(desc)
                    .size(m.caption_size)
                    .color(p.text_secondary),
            );
            if is_error {
                ui.add_space(10.0);
                if styled_button(ui, p, m, "重试", ButtonKind::Secondary, true, false).clicked() {
                    retry = true;
                }
            }
        },
    );
    retry
}

fn chart_headers(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    title: &str,
    subtitle: &str,
) {
    ui.label(
        RichText::new(title)
            .size(m.h3_size)
            .strong()
            .color(p.text_primary),
    );
    ui.add_space(3.0);
    ui.label(
        RichText::new(subtitle)
            .size(m.caption_size)
            .color(p.text_secondary),
    );
    ui.add_space(8.0);
}

pub fn line_chart_body(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    title: &str,
    subtitle: &str,
    footer: &str,
    unit: &str,
    x_labels: &[&str],
    series: &[LineSeries<'_>],
    hidden: &mut [bool],
    selected: &mut Option<usize>,
    state: ChartState<'_>,
) -> bool {
    ui.set_width(ui.available_width());
    chart_headers(ui, p, m, title, subtitle);
    let mut retry = false;
    match state {
        ChartState::Ready => {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(12.0, 4.0);
                for (i, item) in series.iter().enumerate() {
                    let active = !hidden.get(i).copied().unwrap_or(false);
                    if legend_item(ui, p, m, item.name, item.color, active, true).clicked() {
                        if let Some(slot) = hidden.get_mut(i) {
                            *slot = !*slot;
                        }
                    }
                }
            });
            ui.add_space(4.0);
            plot_line_chart(ui, p, m, x_labels, series, hidden, selected, unit, title);
        }
        _ => {
            retry = state_placeholder(ui, p, m, state);
        }
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new(footer)
            .size(m.caption_size)
            .color(p.text_muted),
    );
    retry
}

pub fn bar_chart_body(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    title: &str,
    subtitle: &str,
    footer: &str,
    unit: &str,
    series_name: &str,
    categories: &[&str],
    values: &[f64],
    color: Color32,
    selected: &mut Option<usize>,
    state: ChartState<'_>,
) -> bool {
    ui.set_width(ui.available_width());
    chart_headers(ui, p, m, title, subtitle);
    let mut retry = false;
    match state {
        ChartState::Ready => {
            ui.horizontal_wrapped(|ui| {
                legend_item(ui, p, m, series_name, color, true, false);
            });
            ui.add_space(4.0);
            plot_bar_chart(
                ui, p, m, categories, values, color, selected, unit, title, series_name,
            );
        }
        _ => {
            retry = state_placeholder(ui, p, m, state);
        }
    }
    ui.add_space(6.0);
    ui.label(
        RichText::new(footer)
            .size(m.caption_size)
            .color(p.text_muted),
    );
    retry
}

fn draw_line_segment(
    painter: &egui::Painter,
    from: Pos2,
    to: Pos2,
    color: Color32,
    dashed: bool,
) {
    if !dashed {
        painter.line_segment([from, to], Stroke::new(2.0, color));
        return;
    }
    let delta = to - from;
    let length = delta.length();
    if length <= 0.0 {
        return;
    }
    let direction = delta / length;
    let dash = 7.0;
    let gap = 5.0;
    let mut offset = 0.0;
    while offset < length {
        let end = (offset + dash).min(length);
        painter.line_segment(
            [from + direction * offset, from + direction * end],
            Stroke::new(2.0, color),
        );
        offset += dash + gap;
    }
}

fn draw_series_marker(
    painter: &egui::Painter,
    center: Pos2,
    color: Color32,
    series_index: usize,
) {
    if series_index % 2 == 0 {
        painter.rect_filled(
            Rect::from_center_size(center, Vec2::splat(6.0)),
            CornerRadius::ZERO,
            color,
        );
    } else {
        let radius = 4.5;
        let points = vec![
            Pos2::new(center.x, center.y - radius),
            Pos2::new(center.x + radius, center.y),
            Pos2::new(center.x, center.y + radius),
            Pos2::new(center.x - radius, center.y),
        ];
        painter.add(egui::Shape::convex_polygon(points, color, Stroke::NONE));
    }
}

#[allow(clippy::too_many_arguments)]
fn plot_line_chart(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    x_labels: &[&str],
    series: &[LineSeries<'_>],
    hidden: &[bool],
    selected: &mut Option<usize>,
    unit: &str,
    title: &str,
) {
    let n = x_labels.len();
    if n == 0 {
        return;
    }
    let mut summary_min = f64::INFINITY;
    let mut summary_max = f64::NEG_INFINITY;
    for (index, item) in series.iter().enumerate() {
        if hidden.get(index).copied().unwrap_or(false) {
            continue;
        }
        for value in item.values.iter().take(n) {
            if value.is_finite() {
                summary_min = summary_min.min(*value);
                summary_max = summary_max.max(*value);
            }
        }
    }
    let accessible = if summary_min.is_finite() {
        format!(
            "折线图：{title}。最高 {} {}，最低 {} {}",
            fmt_thousands(summary_max),
            unit,
            fmt_thousands(summary_min),
            unit
        )
    } else {
        format!("折线图：{title}。暂无数据")
    };
    let width = ui.available_width().max(220.0);
    let height = 196.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &accessible));

    let plot = Rect::from_min_max(
        pos2(rect.left() + 48.0, rect.top() + 8.0),
        pos2(rect.right() - 16.0, rect.bottom() - 26.0),
    );

    if response.has_focus() {
        let (left, right, home, end, esc) = ui.ctx().input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Home),
                i.key_pressed(egui::Key::End),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if left || right || home || end || esc {
            let next = if esc {
                None
            } else if home {
                Some(0)
            } else if end {
                Some(n - 1)
            } else if let Some(current) = *selected {
                if left {
                    Some(current.saturating_sub(1))
                } else {
                    Some((current + 1).min(n - 1))
                }
            } else {
                Some(0)
            };
            *selected = next;
        }
    }

    let hover_pos = response.hover_pos();
    let hover_idx = hover_pos.and_then(|pos| {
        if plot.expand(6.0).contains(pos) {
            let t = ((pos.x - plot.left()) / plot.width().max(1.0)).clamp(0.0, 1.0);
            Some((t * (n - 1) as f32).round() as usize)
        } else {
            None
        }
    });
    if response.clicked() {
        response.request_focus();
        if let Some(pos) = response.interact_pointer_pos() {
            if plot.expand(6.0).contains(pos) {
                let t = ((pos.x - plot.left()) / plot.width().max(1.0)).clamp(0.0, 1.0);
                *selected = Some((t * (n - 1) as f32).round() as usize);
            }
        }
    }
    let active_idx = hover_idx.or(*selected).filter(|i| *i < n);

    let active: Vec<(usize, &LineSeries<'_>)> = series
        .iter()
        .enumerate()
        .filter(|(i, _)| !hidden.get(*i).copied().unwrap_or(false))
        .collect();

    if active.is_empty() {
        let painter = ui.painter();
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "所有系列已隐藏",
            FontId::proportional(m.caption_size),
            p.text_muted,
        );
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                CornerRadius::ZERO,
                Stroke::new(2.0, p.focus_ring),
                StrokeKind::Outside,
            );
        }
        return;
    }

    let mut ymin = f64::INFINITY;
    let mut ymax = f64::NEG_INFINITY;
    for (_, item) in &active {
        for value in item.values.iter().take(n) {
            if value.is_finite() {
                ymin = ymin.min(*value);
                ymax = ymax.max(*value);
            }
        }
    }
    if !ymin.is_finite() {
        let painter = ui.painter();
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "暂无数据",
            FontId::proportional(m.caption_size),
            p.text_muted,
        );
        return;
    }

    let (axis_min, axis_max, ticks) = nice_ticks(ymin, ymax, 5);
    let y_for = |value: f64| -> f32 {
        let t = ((value - axis_min) / (axis_max - axis_min)).clamp(0.0, 1.0);
        plot.bottom() - t as f32 * plot.height()
    };
    let x_for = |index: usize| -> f32 {
        if n <= 1 {
            plot.center().x
        } else {
            plot.left() + plot.width() * index as f32 / (n - 1) as f32
        }
    };

    let painter = ui.painter();
    let axis_font = FontId::proportional(m.caption_size);
    let tick_font = FontId::monospace(m.caption_size);
    for tick in &ticks {
        let y = y_for(*tick);
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, p.border_subtle),
        );
        painter.text(
            pos2(rect.left() + 38.0, y),
            Align2::RIGHT_CENTER,
            fmt_thousands(*tick),
            tick_font.clone(),
            p.text_muted,
        );
    }
    painter.line_segment(
        [pos2(plot.left(), plot.top()), pos2(plot.left(), plot.bottom())],
        Stroke::new(1.0, p.border_control),
    );
    painter.line_segment(
        [pos2(plot.left(), plot.bottom()), pos2(plot.right(), plot.bottom())],
        Stroke::new(1.0, p.border_control),
    );

    let label_step = ((n + 5) / 6).max(1);
    for (i, label) in x_labels.iter().enumerate() {
        if i == 0 || i == n - 1 || (i % label_step == 0 && n - 1 - i >= label_step / 2) {
            painter.text(
                pos2(x_for(i), plot.bottom() + 13.0),
                Align2::CENTER_CENTER,
                *label,
                axis_font.clone(),
                p.text_muted,
            );
        }
    }

    if let Some(index) = active_idx {
        let ax = x_for(index);
        painter.line_segment(
            [pos2(ax, plot.top()), pos2(ax, plot.bottom())],
            Stroke::new(1.0, p.border_strong),
        );
    }

    for (series_index, item) in &active {
        let mut prev: Option<Pos2> = None;
        for i in 0..n {
            let value = item.values.get(i).copied().unwrap_or(f64::NAN);
            if value.is_finite() {
                let pt = pos2(x_for(i), y_for(value));
                if let Some(previous) = prev {
                    draw_line_segment(
                        painter,
                        previous,
                        pt,
                        item.color,
                        *series_index % 2 == 1,
                    );
                }
                prev = Some(pt);
            } else {
                prev = None;
            }
        }
    }

    for (series_index, item) in &active {
        for i in 0..n {
            if n > 12 && active_idx != Some(i) {
                continue;
            }
            let value = item.values.get(i).copied().unwrap_or(f64::NAN);
            if !value.is_finite() {
                continue;
            }
            let center = pos2(x_for(i), y_for(value));
            draw_series_marker(painter, center, item.color, *series_index);
            if active_idx == Some(i) {
                painter.rect_stroke(
                    Rect::from_center_size(center, Vec2::splat(12.0)),
                    CornerRadius::ZERO,
                    Stroke::new(2.0, p.text_primary),
                    StrokeKind::Inside,
                );
            }
        }
    }

    let show_tooltip = hover_idx.is_some() || (response.has_focus() && selected.is_some());
    if show_tooltip {
        if let Some(index) = active_idx {
            let mut rows: Vec<(Color32, String)> = Vec::new();
            for (_, item) in &active {
                if let Some(value) = item.values.get(index).copied().filter(|v| v.is_finite()) {
                    rows.push((
                        item.color,
                        format!("{}：{} {}", item.name, fmt_thousands(value), unit),
                    ));
                }
            }
            let first_value = active[0].1.values.get(index).copied().unwrap_or(ymax);
            let default_anchor = pos2(x_for(index), y_for(first_value));
            let anchor = hover_pos.unwrap_or(default_anchor);
            draw_tooltip(
                painter,
                p,
                m,
                rect,
                anchor,
                x_labels.get(index).copied().unwrap_or(""),
                &rows,
            );
        }
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::ZERO,
            Stroke::new(2.0, p.focus_ring),
            StrokeKind::Outside,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn plot_bar_chart(
    ui: &mut Ui,
    p: Palette,
    m: DensityMetrics,
    categories: &[&str],
    values: &[f64],
    color: Color32,
    selected: &mut Option<usize>,
    unit: &str,
    title: &str,
    series_name: &str,
) {
    let n = categories.len().min(values.len());
    if n == 0 {
        return;
    }
    let mut summary_min = f64::INFINITY;
    let mut summary_max = f64::NEG_INFINITY;
    for value in values.iter().take(n) {
        if value.is_finite() {
            summary_min = summary_min.min(*value);
            summary_max = summary_max.max(*value);
        }
    }
    let accessible = if summary_min.is_finite() {
        format!(
            "条形图：{title}。最高 {} {}，最低 {} {}",
            fmt_thousands(summary_max),
            unit,
            fmt_thousands(summary_min),
            unit
        )
    } else {
        format!("条形图：{title}。暂无数据")
    };
    let width = ui.available_width().max(220.0);
    let height = 196.0;
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &accessible));
    let plot = Rect::from_min_max(
        pos2(rect.left() + 56.0, rect.top() + 8.0),
        pos2(rect.right() - 16.0, rect.bottom() - 26.0),
    );

    if response.has_focus() {
        let (left, right, home, end, esc) = ui.ctx().input(|i| {
            (
                i.key_pressed(egui::Key::ArrowLeft),
                i.key_pressed(egui::Key::ArrowRight),
                i.key_pressed(egui::Key::Home),
                i.key_pressed(egui::Key::End),
                i.key_pressed(egui::Key::Escape),
            )
        });
        if left || right || home || end || esc {
            let next = if esc {
                None
            } else if home {
                Some(0)
            } else if end {
                Some(n - 1)
            } else if let Some(current) = *selected {
                if left {
                    Some(current.saturating_sub(1))
                } else {
                    Some((current + 1).min(n - 1))
                }
            } else {
                Some(0)
            };
            *selected = next;
        }
    }

    let band = plot.width() / n as f32;
    let hover_pos = response.hover_pos();
    let hover_idx = hover_pos.and_then(|pos| {
        if plot.expand(6.0).contains(pos) {
            Some((((pos.x - plot.left()) / band.max(1.0)).floor() as isize).clamp(0, n as isize - 1) as usize)
        } else {
            None
        }
    });
    if response.clicked() {
        response.request_focus();
        if let Some(pos) = response.interact_pointer_pos() {
            if plot.expand(6.0).contains(pos) {
                let index = (((pos.x - plot.left()) / band.max(1.0)).floor() as isize)
                    .clamp(0, n as isize - 1) as usize;
                *selected = Some(index);
            }
        }
    }
    let active_idx = hover_idx.or(*selected).filter(|i| *i < n);

    let max_value = values.iter().take(n).fold(0.0_f64, |acc, value| acc.max(*value));
    let (axis_max, ticks) = zero_ticks(max_value, 5);
    let y_for = |value: f64| -> f32 {
        let t = (value / axis_max.max(1e-9)).clamp(0.0, 1.0);
        plot.bottom() - t as f32 * plot.height()
    };

    let painter = ui.painter();
    let axis_font = FontId::proportional(m.caption_size);
    let tick_font = FontId::monospace(m.caption_size);
    for tick in &ticks {
        let y = y_for(*tick);
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0, p.border_subtle),
        );
        painter.text(
            pos2(rect.left() + 46.0, y),
            Align2::RIGHT_CENTER,
            fmt_thousands(*tick),
            tick_font.clone(),
            p.text_muted,
        );
    }
    painter.line_segment(
        [pos2(plot.left(), plot.top()), pos2(plot.left(), plot.bottom())],
        Stroke::new(1.0, p.border_control),
    );
    painter.line_segment(
        [pos2(plot.left(), plot.bottom()), pos2(plot.right(), plot.bottom())],
        Stroke::new(1.0, p.border_control),
    );

    for i in 0..n {
        let center_x = plot.left() + band * (i as f32 + 0.5);
        let bar_width = (band * 0.6).clamp(4.0, 40.0).min((band - 4.0).max(4.0));
        let bar_rect = Rect::from_min_max(
            pos2(center_x - bar_width * 0.5, y_for(values[i])),
            pos2(center_x + bar_width * 0.5, plot.bottom()),
        );
        painter.rect_filled(bar_rect, CornerRadius::ZERO, color);
        if active_idx == Some(i) {
            painter.rect_stroke(
                bar_rect,
                CornerRadius::ZERO,
                Stroke::new(2.0, p.text_primary),
                StrokeKind::Inside,
            );
            painter.text(
                pos2(center_x, (bar_rect.top() - 9.0).max(rect.top() + 6.0)),
                Align2::CENTER_CENTER,
                fmt_thousands(values[i]),
                axis_font.clone(),
                p.text_primary,
            );
        }
        painter.text(
            pos2(center_x, plot.bottom() + 13.0),
            Align2::CENTER_CENTER,
            categories[i],
            axis_font.clone(),
            p.text_muted,
        );
    }

    let show_tooltip = hover_idx.is_some() || (response.has_focus() && selected.is_some());
    if show_tooltip {
        if let Some(index) = active_idx {
            let center_x = plot.left() + band * (index as f32 + 0.5);
            let default_anchor = pos2(center_x, y_for(values[index]));
            let anchor = hover_pos.unwrap_or(default_anchor);
            let rows = vec![(
                color,
                format!(
                    "{}：{} {}",
                    series_name,
                    fmt_thousands(values[index]),
                    unit
                ),
            )];
            draw_tooltip(
                painter,
                p,
                m,
                rect,
                anchor,
                categories[index],
                &rows,
            );
        }
    }

    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            CornerRadius::ZERO,
            Stroke::new(2.0, p.focus_ring),
            StrokeKind::Outside,
        );
    }
}
