use std::{cell::Cell, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement, Pixels, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
use gpui_material_components::{
    ButtonColors, ButtonShape, ButtonVariant, ControlElevations, ControlShapes, ControlSize, Icon,
    IconName, Menu, MenuItem, SemanticTone,
    button_composition::{ButtonPart, Segment},
};
use gpui_material_foundation::current_material_strings;
use gpui_material_theme::Elevation;

use super::{
    ButtonGroupItem, Command, Decoration, ItemContent, ToggleChange, TriggerContent,
    layout::{required_device_pixels, sanitize_scale_factor, visible_count},
    measure::{LayoutMeasure, MeasuredIndicatorBounds},
    render::SyncedGroupState,
};

pub(super) struct ResolvedOverflow {
    pub(super) measured: Option<Pixels>,
    pub(super) available: Pixels,
    pub(super) overflow_width: Pixels,
    pub(super) shown: usize,
    pub(super) overflow: bool,
    pub(super) is_probe: bool,
}

pub(super) fn resolve_overflow(
    measure: &Cell<LayoutMeasure>,
    preferred: &[Pixels],
    gap: Pixels,
    preferred_trigger: Pixels,
    viewport_width: Pixels,
    scale_factor: f32,
) -> ResolvedOverflow {
    let mut current = measure.get();
    let measured = current.width;
    let mut available = measured.unwrap_or(viewport_width);
    let mut overflow_width = preferred_trigger.min(available.max(px(1.)));
    let mut shown = visible_count(preferred, gap, overflow_width, available, scale_factor);
    let mut overflow = shown < preferred.len();
    let mut is_probe = false;

    if let Some(measured_width) = measured {
        if !overflow {
            if current.viewport_anchor != viewport_width
                || current.known_space != measured_width
                || current.constrained
                || current.clamped_ceiling.is_some()
            {
                current.viewport_anchor = viewport_width;
                current.known_space = measured_width;
                current.constrained = false;
                current.clamped_ceiling = None;
                measure.set(current);
            }
        } else if viewport_width < current.viewport_anchor {
            current.viewport_anchor = viewport_width;
            current.known_space = current.known_space.min(viewport_width).max(measured_width);
            measure.set(current);
        } else if viewport_width > current.viewport_anchor && !current.constrained {
            let collapsed_dp = required_device_pixels(
                &preferred[..shown],
                gap,
                Some(overflow_width),
                scale_factor,
            );
            let measured_dp = f32::from(measured_width) * sanitize_scale_factor(scale_factor);
            let shrink_wrapped = measured_dp <= collapsed_dp + 1.;
            if shrink_wrapped {
                let delta = viewport_width - current.viewport_anchor;
                let base = current.known_space.max(measured_width);
                let probe_available = (base + delta).min(viewport_width);
                let probe_overflow_width = preferred_trigger.min(probe_available.max(px(1.)));
                let probe_shown = visible_count(
                    preferred,
                    gap,
                    probe_overflow_width,
                    probe_available,
                    scale_factor,
                );
                if probe_shown > shown {
                    available = probe_available;
                    overflow_width = probe_overflow_width;
                    shown = probe_shown;
                    overflow = shown < preferred.len();
                    is_probe = true;
                    current.viewport_anchor = viewport_width;
                    measure.set(current);
                }
            } else {
                current.viewport_anchor = viewport_width;
                current.known_space = measured_width;
                measure.set(current);
            }
        }
    }

    ResolvedOverflow {
        measured: (!is_probe).then_some(measured).flatten(),
        available,
        overflow_width,
        shown,
        overflow,
        is_probe,
    }
}

impl ButtonGroupItem {
    pub(super) fn render_overflow(
        self,
        selected: Option<bool>,
        command: Option<Command>,
        group_tone: SemanticTone,
    ) -> MenuItem {
        let mut entry = MenuItem::new(self.id, self.label.clone())
            .disabled(self.disabled)
            .tone(self.tone.unwrap_or(group_tone));
        if let Some(checked) = selected {
            entry = entry.checked(checked);
        }
        if let ItemContent::LeadingIcon(icon) | ItemContent::Icon(icon) = self.content {
            entry = entry.leading(move || icon());
        }
        if let Some(content) = self.overflow_content {
            entry = entry.content(move || content());
        }
        if let Some(command) = command {
            entry = entry.on_activate(move |window, cx| command(window, cx));
        }
        entry
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn reconcile_overflow_focus(
    shown: usize,
    overflow: bool,
    synced: &SyncedGroupState,
    focus: &[(FocusHandle, bool)],
    on_overflow_open_change: &Option<ToggleChange>,
    window: &mut Window,
    cx: &mut App,
) {
    if overflow {
        if let Some(displaced) = synced.handles[shown..]
            .iter()
            .find(|handle| handle.is_focused(window))
        {
            move_focus_after_layout(displaced.clone(), synced.overflow_focus.clone(), window);
        }
    } else if let Some(previous) = synced.previous_visible {
        let was_open = synced.menu_open.replace(false);
        if (synced.overflow_focus.is_focused(window)
            || was_open && synced.scope.contains_focused(window, cx))
            && let Some(replacement) = focus
                .iter()
                .skip(previous)
                .chain(focus)
                .find(|(_, enabled)| *enabled)
            && let Some(displaced) = window.focused(cx)
        {
            move_focus_after_layout(displaced, replacement.0.clone(), window);
        }
        if was_open && let Some(on_change) = on_overflow_open_change.clone() {
            window.defer(cx, move |window, cx| on_change(false, window, cx));
        }
    }
}

pub(super) struct OverflowMenuParams {
    pub(super) group_id: ElementId,
    pub(super) hidden: Vec<MenuItem>,
    pub(super) segment: Option<Segment>,
    pub(super) shapes: ControlShapes,
    pub(super) size: ControlSize,
    pub(super) button_shape: ButtonShape,
    pub(super) appearance: ButtonVariant,
    pub(super) tone: SemanticTone,
    pub(super) use_unified_track: bool,
    pub(super) overflow_width: Pixels,
    pub(super) tab_stop: bool,
    pub(super) menu_open: Rc<Cell<bool>>,
    pub(super) overflow_focus: FocusHandle,
    pub(super) overflow_label: Option<SharedString>,
    pub(super) overflow_trigger: Option<TriggerContent>,
    pub(super) overflow_open: Option<bool>,
    pub(super) on_overflow_open_change: Option<ToggleChange>,
    pub(super) overflow_content: Option<Decoration>,
    pub(super) measured_bounds: Option<Rc<MeasuredIndicatorBounds>>,
}

pub(super) fn build_overflow_trigger(
    params: OverflowMenuParams,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let trigger_id = ElementId::from((params.group_id.clone(), "overflow"));
    let overflow_label = params.overflow_label.unwrap_or_else(|| {
        SharedString::from(current_material_strings(window, cx).more_actions.clone())
    });
    let menu_label = overflow_label.clone();
    let content = params.overflow_trigger;
    let menu_open = params.menu_open;
    let overflow_focus = params.overflow_focus;
    let use_unified_track = params.use_unified_track;
    let appearance = params.appearance;
    let menu = Menu::composed(
        (params.group_id, "overflow-menu"),
        params.hidden,
        move |open, toggle| {
            menu_open.set(open);
            let return_focus = overflow_focus.clone();
            let button = ButtonPart::new(trigger_id, overflow_label, params.overflow_width)
                .size(params.size)
                .shape(params.button_shape)
                .variant(appearance)
                .tone(params.tone)
                .segment(params.segment)
                .shapes(params.shapes)
                .when(use_unified_track, |button| {
                    button
                        .colors(ButtonColors {
                            container: Some(gpui::transparent_black()),
                            ..Default::default()
                        })
                        .when(appearance == ButtonVariant::Elevated, |button| {
                            button.elevations(ControlElevations {
                                resting: Some(Elevation::Level0),
                                ..Default::default()
                            })
                        })
                })
                .track_focus(&overflow_focus)
                .tab_stop(params.tab_stop)
                .on_accessible_activate(move |window, cx| {
                    return_focus.focus(window, cx);
                    toggle(window, cx);
                });
            match content {
                Some(content) => button.content(content(open)),
                None => button.icon(Icon::new(IconName::ArrowDropDown)),
            }
            .into_any_element()
        },
    )
    .accessible_label(menu_label)
    .when_some(params.overflow_open, Menu::open)
    .when_some(params.on_overflow_open_change, |menu, change| {
        menu.on_open_change(move |open, window, cx| change(open, window, cx))
    })
    .when_some(params.overflow_content, |menu, content| {
        menu.content(move || content())
    });
    if let Some(bounds_sink) = params.measured_bounds.filter(|_| use_unified_track) {
        div()
            .relative()
            .flex_none()
            .child(
                gpui::canvas(
                    move |bounds, _, _| bounds_sink.record_segment(bounds, false),
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(menu)
            .into_any_element()
    } else {
        menu.into_any_element()
    }
}

fn move_focus_after_layout(from: FocusHandle, to: FocusHandle, window: &Window) {
    window.on_next_frame(move |window, cx| {
        if window.focused(cx).is_none() || from.is_focused(window) {
            to.focus(window, cx);
        }
    });
}
