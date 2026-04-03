//! RustCN UI — shadcn/ui port for Leptos.
//!
//! Beautifully designed components built on [Leptix](https://leptix.rantai.dev/) primitives
//! and styled with Tailwind CSS. A 1:1 port of [shadcn/ui](https://ui.shadcn.com/) for the
//! Rust/Leptos ecosystem.

pub use rustcn_core as core;

// Phase 1 — Foundation
#[cfg(feature = "button")]
pub use rustcn_button as button;

#[cfg(feature = "card")]
pub use rustcn_card as card;

#[cfg(feature = "input")]
pub use rustcn_input as input;

#[cfg(feature = "textarea")]
pub use rustcn_textarea as textarea;

#[cfg(feature = "badge")]
pub use rustcn_badge as badge;

#[cfg(feature = "alert")]
pub use rustcn_alert as alert;

#[cfg(feature = "skeleton")]
pub use rustcn_skeleton as skeleton;

#[cfg(feature = "label")]
pub use rustcn_label as label;

#[cfg(feature = "separator")]
pub use rustcn_separator as separator;

#[cfg(feature = "aspect-ratio")]
pub use rustcn_aspect_ratio as aspect_ratio;

#[cfg(feature = "progress")]
pub use rustcn_progress as progress;

#[cfg(feature = "avatar")]
pub use rustcn_avatar as avatar;

// Phase 2 — Form Controls & Interactive
#[cfg(feature = "checkbox")]
pub use rustcn_checkbox as checkbox;

#[cfg(feature = "switch")]
pub use rustcn_switch as switch;

#[cfg(feature = "radio-group")]
pub use rustcn_radio_group as radio_group;

#[cfg(feature = "slider")]
pub use rustcn_slider as slider;

#[cfg(feature = "toggle")]
pub use rustcn_toggle as toggle;

#[cfg(feature = "toggle-group")]
pub use rustcn_toggle_group as toggle_group;

#[cfg(feature = "accordion")]
pub use rustcn_accordion as accordion;

#[cfg(feature = "tabs")]
pub use rustcn_tabs as tabs;

#[cfg(feature = "collapsible")]
pub use rustcn_collapsible as collapsible;

#[cfg(feature = "scroll-area")]
pub use rustcn_scroll_area as scroll_area;

// Phase 3 — Overlays
#[cfg(feature = "dialog")]
pub use rustcn_dialog as dialog;

#[cfg(feature = "alert-dialog")]
pub use rustcn_alert_dialog as alert_dialog;

#[cfg(feature = "popover")]
pub use rustcn_popover as popover;

#[cfg(feature = "tooltip")]
pub use rustcn_tooltip as tooltip;

#[cfg(feature = "hover-card")]
pub use rustcn_hover_card as hover_card;

#[cfg(feature = "sheet")]
pub use rustcn_sheet as sheet;

// Phase 4 — Menus & Complex
#[cfg(feature = "dropdown-menu")]
pub use rustcn_dropdown_menu as dropdown_menu;

#[cfg(feature = "context-menu")]
pub use rustcn_context_menu as context_menu;

#[cfg(feature = "menubar")]
pub use rustcn_menubar as menubar;

#[cfg(feature = "select")]
pub use rustcn_select as select;

#[cfg(feature = "navigation-menu")]
pub use rustcn_navigation_menu as navigation_menu;

#[cfg(feature = "toast")]
pub use rustcn_toast as toast;

// Phase 5 — Remaining
#[cfg(feature = "table")]
pub use rustcn_table as table;

#[cfg(feature = "breadcrumb")]
pub use rustcn_breadcrumb as breadcrumb;

#[cfg(feature = "pagination")]
pub use rustcn_pagination as pagination;

#[cfg(feature = "drawer")]
pub use rustcn_drawer as drawer;

#[cfg(feature = "kbd")]
pub use rustcn_kbd as kbd;

#[cfg(feature = "spinner")]
pub use rustcn_spinner as spinner;

#[cfg(feature = "input-group")]
pub use rustcn_input_group as input_group;

#[cfg(feature = "form")]
pub use rustcn_form as form;

#[cfg(feature = "otp-field")]
pub use rustcn_otp_field as otp_field;

#[cfg(feature = "password-toggle")]
pub use rustcn_password_toggle as password_toggle;

#[cfg(feature = "visually-hidden")]
pub use rustcn_visually_hidden as visually_hidden;
