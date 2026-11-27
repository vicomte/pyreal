//! Settings: the pages both other interfaces show, from the shared options sheet
//! ([`pyreal_client_contract::options::sheet`]) as this interface sees it, then this interface's
//! own controls and the key bindings.
//!
//! * **Character**: the character's own options, which the server keeps.
//! * **Chat**: the chat input's style and the log window's opacity, active and inactive, across
//!   the top; under them the five tabs listed on the left, and on the right the chosen tab's name,
//!   whether it shows its unread count, whether it is popped out and (but for the main tab) its
//!   opacity so, kept with this interface's settings, then its chat window's channels, which the
//!   server keeps: the same filter the tab's own menu sets.
//! * **Interface**: this interface's scale (Auto, or one of the steps the window offers, with a
//!   note naming the window a larger one needs), UI Blur and the windows' own settings, then the
//!   HUD's.
//! * **Graphics**: the screen (the window's resolution first), the quality presets with the render
//!   scale, then the world's lighting, sky and surfaces, each effect greyed with its reason where
//!   what it needs is off.
//! * **Sound**: the profile's sounds.
//! * **Controls**: how the movement keys move the character, which way the pointer turns the
//!   camera, its speeds and limits, how quickly it comes round behind the character and whether
//!   it leans with the ground (the profile's Align Camera to Slope, which the other interfaces'
//!   cameras follow too), and the pad: whether it is read, its sticks' dead zone and its camera
//!   speed.
//! * **Key Bindings**: every bindable action, rebound by pressing the new key.
//!
//! Every sheet row, its caption and where its value is kept is the sheet's; every value shown is
//! the shared store's or the game's, so a change made in another interface shows here. A choice of
//! several is a dropdown box whose list opens over the window.

use pyreal_client_contract::options::auto_quality;
use pyreal_client_contract::options::fidelity;
use pyreal_client_contract::options::names;
use pyreal_client_contract::options::sheet::{self, Impact, PageId, Row, Value};
use pyreal_client_contract::options::store;
use pyreal_client_contract::view::PrefValue;
use pyreal_client_contract::UiRequest;

use super::Windows;
use crate::art::Family;
use crate::draw::Rect;
use crate::ui::game::{GameState, KeyRequest, KEY_GROUPS};
use crate::ui::kit::{self, Ctx};
use crate::ui::paint::{Align, Painter, TextStyle};
use crate::ui::Outcome;

/// The window's tabs, in order.
const TABS: [&str; 7] = [
    "Character",
    "Chat",
    "Interface",
    "Graphics",
    "Sound",
    "Controls",
    "Key Bindings",
];

/// The tab index of each page.
pub mod tab {
    pub const CHARACTER: usize = 0;
    pub const CHAT: usize = 1;
    pub const INTERFACE: usize = 2;
    pub const GRAPHICS: usize = 3;
    pub const SOUND: usize = 4;
    pub const CONTROLS: usize = 5;
    pub const KEYS: usize = 6;
}

/// How many keys a row of the key bindings page shows.
pub const KEY_SLOTS: usize = 3;

/// The caption of the window's size, first under Screen.
pub const RESOLUTION_CAPTION: &str = "Resolution";

/// What the window's size does, for its tooltip.
const RESOLUTION_NOTE: &str = if cfg!(target_os = "macos") {
    "Sets the window's size. Dragging the window's edges sets it too. On a Retina screen the game \
     draws twice the detail across and down at each size. Full screen uses the screen's own size, \
     and Render Scale sets how much detail it draws there."
} else {
    "Sets the window's size. Dragging the window's edges sets it too. Full screen uses the \
     screen's own size, and Render Scale sets how much detail it draws there."
};

/// The caption of the interface scale's row, first under Windows.
const SCALE_CAPTION: &str = "Interface Scale";

/// What the interface scale does, for its tooltip.
const SCALE_NOTE: &str =
    "Sets the size of the windows, text and HUD. Auto picks the largest size that fits the window.";

/// The caption of the status bar style's row, first under HUD, and what it does.
const STATUS_STYLE_CAPTION: &str = "Status Bar Style";
const STATUS_STYLE_NOTE: &str = "Sets what the health, stamina and mana bars show.";

/// The caption of the waypoints' row, under the status bar style, and what it does.
const WAYPOINTS_CAPTION: &str = "Waypoints";
const WAYPOINTS_NOTE: &str =
    "Sets where the arrow to a waypoint is shown. On Character lays a ring with an arrow on the ground around your character. Neither is shown in dungeons.";

/// The caption of the assess on hover row, under the waypoints, and what it does.
const ASSESS_ON_HOVER_CAPTION: &str = "Assess on Hover";
const ASSESS_ON_HOVER_NOTE: &str =
    "Assesses an item when the pointer rests on it in your packs, a loot window or a vendor's stock, and shows its details in the tooltip. With it off, the tooltip shows details only for items you have already assessed.";

/// The caption of the worn-item comparison's row, under assess on hover, and what it does.
const COMPARE_WORN_CAPTION: &str = "Compare With Worn Items";
const COMPARE_WORN_NOTE: &str =
    "Shows what you wear in the same place beside an item's details. Without it, hold Shift to compare.";

/// The caption of the effects ending soon row, under the worn-item comparison, and what it does.
const EFFECTS_ENDING_CAPTION: &str = "Effects Ending Soon";
const EFFECTS_ENDING_NOTE: &str =
    "Shows each beneficial effect near its end as an icon with its time left under the effect icons, and says which one is ending. Harmful effects show there while they last.";
/// The caption of the low health warning's row, under the comparison, and what it does.
const LOW_HEALTH_CAPTION: &str = "Low Health Warning";
const LOW_HEALTH_NOTE: &str =
    "Reddens the edges of the screen and makes the health bar glow when your health falls this low.";

/// The caption of the death recap's row, under the low health warning, and what it does.
const DEATH_RECAP_CAPTION: &str = "Open Journal on Death";
const DEATH_RECAP_NOTE: &str =
    "Opens the Journal at its Deaths tab when you die. The tab names what killed you and lists the last hits you took. It keeps your last 10 deaths until you log out.";

/// The caption of the chat input's row, at the top of the Chat page, and what it does.
const CHAT_INPUT_CAPTION: &str = "Chat Input";
const CHAT_INPUT_NOTE: &str =
    "Modern shows who a tell goes to in a box before the message and keeps it for the next line. Classic works as the original game did.";

/// The interface scale's first choice: the largest scale the window offers, up to 200%.
pub const AUTOMATIC_SCALE: &str = "Auto";

/// A dropdown box's list, open over the window.
#[derive(Debug, Clone)]
pub struct OpenMenu {
    /// The caption of the row whose box it opened from.
    pub key: String,
    /// The box, where it was last drawn.
    pub anchor: Rect,
    pub names: Vec<String>,
    /// The choice the box shows.
    pub at: usize,
    /// The first row shown of a long list.
    pub top: usize,
}

/// The window's own state.
#[derive(Debug, Default)]
pub struct OptionsState {
    pub tab: usize,
    /// Each page's scroll.
    pub scroll: [f32; TABS.len()],
    /// The key bindings page's group.
    key_group: usize,
    /// The interface scale the player chose; `None` for the automatic one.
    pub scale: Option<f32>,
    /// The window's size in pixels, which says which scales are offered.
    pub window: (f32, f32),
    /// The camera's movement scheme and pointer directions as they stand.
    pub orbit: pyreal_client_runtime::orbit::OrbitSettings,
    /// The pad's settings as they stand.
    pub pad: crate::pad::PadSettings,
    /// Whether the minimap turns with the character.
    pub minimap_rotates: bool,
    /// Whether resting the pointer on an item asks the game to assess it.
    pub assess_on_hover: bool,
    /// Whether item details show what is worn in the same place without Shift held.
    pub compare_worn: bool,
    /// How long before its end an effect shows on the HUD.
    pub effects_ending: crate::ui::hud::effects_ending::EndingSoon,
    /// Which combat numbers show.
    pub combat_numbers: crate::ui::combat_numbers::Switches,
    /// How low health falls before the low health warning shows.
    pub low_health: crate::ui::low_health::LowHealthAt,
    /// Whether the Journal opens at its Deaths tab on a death.
    pub death_recap_opens: bool,
    /// What the vitals' bars read.
    pub status_style: crate::ui::hud::StatusStyle,
    /// Where the way to a waypoint is shown.
    pub waypoint_style: crate::ui::waypoint::WaypointStyle,
    /// How the chat input line works.
    pub chat_style: crate::ui::chat::ChatStyle,
    /// The log window's tab names as they stand.
    pub chat_tabs: crate::options::TabNames,
    /// The log window's opacities as they stand.
    pub chat_opacity: crate::options::ChatOpacity,
    /// Which tabs show their unread count.
    pub chat_unread: [bool; 5],
    /// The tab the Chat page shows the settings of.
    pub chat_tab: usize,
    /// Which tabs are popped out of the dock now.
    pub chat_popped_out: [bool; 5],
    /// A tab the Chat page popped out (`true`) or docked this frame, for the log window.
    pub pop_out: Option<(usize, bool)>,
    /// The quality preset last chosen, shown while the settings still hold it: presets that set
    /// the same values all match them.
    pub preset: Option<usize>,
    /// The dropdown list open over the window, if one is.
    pub menu: Option<OpenMenu>,
    /// A choice made in a dropdown's list this frame, by its row's caption, for its row to act
    /// on.
    menu_choice: Option<(String, usize)>,
    /// Where each control was drawn this frame, by its caption: what a scripted run or a test
    /// clicks.
    pub controls: Vec<(String, Rect)>,
    /// The art packs, while the host offers them: first under Surfaces & Detail.
    pub art_packs: Option<crate::art_packs::ArtPacksView>,
    /// What the player asked of them, for the host.
    pub art_pack_requests: Vec<crate::art_packs::ArtPackRequest>,
}

impl OptionsState {
    /// Where the control captioned `label` was drawn this frame.
    #[must_use]
    pub fn control(&self, label: &str) -> Option<Rect> {
        self.controls
            .iter()
            .find(|(l, _)| l == label)
            .map(|(_, r)| *r)
    }

    /// Choose the `i`th name of the open dropdown list, as a click on it would: what a scripted run
    /// does.
    pub fn choose_in_open_list(&mut self, i: usize) {
        if let Some(menu) = self.menu.take() {
            self.menu_choice = Some((menu.key, i));
        }
    }
}

impl Windows {
    pub(super) fn options(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        body: Rect,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        self.options_page.controls.clear();
        // An open dropdown list takes the presses over it before anything under it is drawn,
        // and a press anywhere else closes it.
        let occluders = ctx.input.occluders.len();
        if let Some(menu) = &self.options_page.menu {
            if kit::dropdown_dismissed(p, ctx, menu.anchor, menu.names.len()) {
                self.options_page.menu = None;
            } else {
                let r = kit::dropdown_list_rect(p, menu.anchor, menu.names.len());
                ctx.input.occluders.push(r);
            }
        }
        let tabs = Rect::new(body.x, body.y, body.w, 26.0 * k);
        for (label, r) in TABS.iter().zip(kit::tab_rects(p, tabs, &TABS)) {
            self.options_page.controls.push(((*label).to_owned(), r));
        }
        if kit::tabs(p, ctx, tabs, &TABS, &mut self.options_page.tab) {
            self.options_page.menu = None;
        }
        let area = Rect::new(body.x, body.y + 36.0 * k, body.w, body.h - 40.0 * k);
        match self.options_page.tab {
            tab::CHARACTER => self.character_options_tab(p, ctx, state, body, out),
            tab::CHAT => self.chat_options(p, ctx, state, area, out),
            tab::INTERFACE | tab::GRAPHICS | tab::SOUND => {
                self.client_options(p, ctx, state, area, out);
            }
            tab::CONTROLS => self.controls_options(p, ctx, area, out),
            tab::KEYS => self.key_bindings(p, ctx, state, area, out),
            _ => {}
        }
        ctx.input.occluders.truncate(occluders);
        // A choice its row was not drawn to take (its page left) is dropped.
        self.options_page.menu_choice = None;
        // The open list, over the page, its choice acted on by its row next frame.
        if let Some(menu) = self.options_page.menu.as_mut() {
            let names: Vec<&str> = menu.names.iter().map(String::as_str).collect();
            if let Some(i) = kit::dropdown_list(p, ctx, menu.anchor, &names, menu.at, &mut menu.top)
            {
                let key = menu.key.clone();
                self.options_page.menu = None;
                self.options_page.menu_choice = Some((key, i));
            }
        }
    }

    /// A dropdown box over `r` for the row captioned `key`, showing `names[at]`: a click opens
    /// its list over the window (or closes it). The choice made in its list, the frame after,
    /// when it is not the one shown.
    pub(super) fn dropdown(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        key: &str,
        r: Rect,
        names: &[&str],
        at: usize,
    ) -> Option<usize> {
        let page = &mut self.options_page;
        let open = page.menu.as_ref().is_some_and(|m| m.key == key);
        if open {
            if let Some(m) = page.menu.as_mut() {
                // The box moves with its page's scroll; its list goes with it.
                m.anchor = r;
            }
        }
        let shown = names.get(at).copied().unwrap_or("");
        if kit::dropdown_box(p, ctx, r, shown, open, !names.is_empty()) {
            page.menu = Some(OpenMenu {
                key: key.to_owned(),
                anchor: r,
                names: names.iter().map(|n| (*n).to_owned()).collect(),
                at,
                top: at.saturating_sub(kit::DROPDOWN_ROWS / 2),
            });
        }
        // Choosing what it already shows changes nothing.
        page.menu_choice
            .take_if(|(k, _)| k == key)
            .map(|(_, i)| i)
            .filter(|i| *i < names.len() && *i != at)
    }

    /// The window's size: a list of the common sizes the screen holds, the dragged size last
    /// when it is none of them, and the screen's size alone, unchangeable, in full screen.
    fn resolution_row(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        control: Rect,
        out: &mut Outcome,
    ) {
        use pyreal_client_contract::resolution::{self, WindowSizes};
        self.mark(RESOLUTION_CAPTION, control);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let window = state.window_sizes.unwrap_or_else(|| WindowSizes {
            size: (
                self.options_page.window.0.round() as u32,
                self.options_page.window.1.round() as u32,
            ),
            ..WindowSizes::default()
        });
        let (names, sizes, at) = resolution::choices(&window);
        if window.full_screen {
            kit::dropdown_box(p, ctx, control, &names[0], false, false);
            return;
        }
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        if let Some(i) = self.dropdown(p, ctx, RESOLUTION_CAPTION, control, &names, at) {
            let (w, h) = sizes[i];
            set_preference(
                names::DISPLAY_RESOLUTION,
                PrefValue::Int(store::mode_desc(w, h)),
                out,
            );
        }
    }

    /// The preset suggested for the graphics card, with a button that sets it while it is not
    /// the one in use.
    fn suggested_preset(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        adapter: &auto_quality::Adapter,
        (list, y, row_h): (Rect, f32, f32),
        out: &mut Outcome,
    ) {
        let k = p.scale;
        let suggested = auto_quality::suggest(adapter);
        self.caption(
            p,
            ctx,
            Rect::new(list.x + 16.0 * k, y, list.w * 0.53, row_h),
            list,
            auto_quality::SUGGESTION_CAPTION,
            Some(auto_quality::SUGGESTION_NOTE),
            None,
            Some(Impact::Information),
        );
        let control = Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
        let label = auto_quality::use_label(adapter);
        let unused = !suggested.in_use(store::inq_value);
        if self.button(p, ctx, control, &label, unused) {
            self.options_page.preset = Some(suggested.0);
            for (name, value) in auto_quality::values_choosing(suggested, adapter) {
                set_preference(name, value, out);
            }
        }
    }

    /// A button, its place noted under its caption.
    pub(super) fn button(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        r: Rect,
        label: &str,
        enabled: bool,
    ) -> bool {
        self.options_page.controls.push((label.to_owned(), r));
        kit::button(p, ctx, r, label, enabled)
    }

    /// Note where the control captioned `label` is.
    fn mark(&mut self, label: &str, r: Rect) {
        self.options_page.controls.push((label.to_owned(), r));
    }

    /// Whether a question of the settings' is up, which takes every press and key: the key
    /// bindings page's, while it waits for a key.
    #[must_use]
    pub fn options_modal(&self, state: &GameState) -> bool {
        state
            .key_bindings
            .as_ref()
            .and_then(|k| k.capture.as_ref())
            .is_some_and(|c| c.question.is_some())
    }

    /// The question the key bindings page asks over everything while it waits for a key.
    pub fn options_questions(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        out: &mut Outcome,
    ) {
        let Some(c) = state.key_bindings.as_ref().and_then(|v| v.capture.as_ref()) else {
            return;
        };
        let (text, buttons): (String, &[&str]) = match &c.question {
            Some(q) => (q.clone(), &["Yes", "No"]),
            None => (
                format!(
                    "Press the key or button for {}.

Press Escape to leave it as it is.",
                    c.caption
                ),
                &["Cancel"],
            ),
        };
        // Waiting for a key, the box takes no key itself, so Enter and Escape can be what is
        // pressed; asking, it is the player's answer it waits for.
        let asking = c.question.is_some();
        if let Some(b) =
            crate::ui::pregame::dialog_box(p, ctx, "Key Bindings", &text, buttons, asking, 0)
        {
            out.key_requests.push(if asking {
                KeyRequest::Answer(b == 0)
            } else {
                KeyRequest::Cancel
            });
        }
    }

    // -----------------------------------------------------------------------------------------
    // Chat
    // -----------------------------------------------------------------------------------------

    fn chat_options(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        area: Rect,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        let heading =
            TextStyle::new(Family::Heading, 18.4, ctx.colours.heading()).edge(ctx.colours.edge());
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let left = area.x + 8.0 * k;
        let width = area.w - 16.0 * k;
        p.text_in(
            &heading,
            Rect::new(left, area.y, width, 28.0 * k),
            Align::Left,
            "Chat Window",
        );
        // The whole window's settings in a strip of three: the input's style, then the docked
        // window's two opacities.
        let gap = 16.0 * k;
        let column = (width - 2.0 * gap) / 3.0;
        let caption_y = area.y + 28.0 * k;
        let control_y = caption_y + 22.0 * k;
        let at = |i: f32| left + i * (column + gap);
        self.caption(
            p,
            ctx,
            Rect::new(at(0.0), caption_y, column, 22.0 * k),
            area,
            CHAT_INPUT_CAPTION,
            Some(CHAT_INPUT_NOTE),
            None,
            Some(Impact::None),
        );
        let input = Rect::new(at(0.0), control_y, column, 26.0 * k);
        self.mark(CHAT_INPUT_CAPTION, input);
        {
            use crate::ui::chat::ChatStyle;
            let names = ChatStyle::ALL.map(ChatStyle::name);
            let shown = ChatStyle::ALL
                .iter()
                .position(|s| *s == self.options_page.chat_style)
                .unwrap_or(0);
            if let Some(i) = self.dropdown(p, ctx, CHAT_INPUT_CAPTION, input, &names, shown) {
                out.settings
                    .push(("chat-input".into(), ChatStyle::ALL[i].word().into()));
            }
        }
        for (i, active) in [(1.0, true), (2.0, false)] {
            p.text_in(
                &label,
                Rect::new(at(i), caption_y, column, 22.0 * k),
                Align::Left,
                opacity_caption(None, active),
            );
            let control = Rect::new(at(i), control_y, column, 26.0 * k);
            self.opacity_slider(p, ctx, control, None, active, out);
        }
        // The tabs listed on the left; what the chosen one shows and how, on the right.
        let top = control_y + 38.0 * k;
        let split = Rect::new(
            left,
            top,
            width,
            (area.bottom() - 42.0 * k - top).max(60.0 * k),
        );
        let list_w = (190.0 * k).min(split.w * 0.4);
        let tabs = Rect::new(split.x, split.y, list_w, split.h);
        let panel = Rect::new(
            tabs.right() + 12.0 * k,
            split.y,
            split.w - list_w - 12.0 * k,
            split.h,
        );
        self.chat_tab_list(p, ctx, tabs);
        self.chat_tab_panel(p, ctx, state, panel, out);
        let defaults = Rect::new(
            area.x + 12.0 * k,
            area.bottom() - 34.0 * k,
            140.0 * k,
            30.0 * k,
        );
        // Every window's filter back to the one this interface starts a character with, and the
        // tabs' names, unread counts and the opacities to their first.
        if self.button(p, ctx, defaults, "Defaults", true) {
            for window in crate::ui::chat::WINDOWS {
                out.requests.push(UiRequest::SetChatWindowFilter {
                    window,
                    mask: crate::ui::chat::default_filter(window),
                });
            }
            for (slot, name) in crate::options::DEFAULT_TAB_NAMES.iter().enumerate() {
                out.settings
                    .push((crate::options::TabNames::key(slot), (*name).to_owned()));
            }
            for slot in 0..CHAT_TABS {
                out.settings
                    .push((crate::options::unread_key(slot), "true".to_owned()));
            }
            let popped = (1..CHAT_TABS).map(Some);
            for slot in std::iter::once(None).chain(popped) {
                for active in [true, false] {
                    out.settings.push((
                        crate::options::ChatOpacity::key(slot, active),
                        crate::options::DEFAULT_CHAT_OPACITY.to_string(),
                    ));
                }
            }
        }
    }

    /// The Chat page's list of the five tabs, the chosen one lit and a popped-out one saying so.
    fn chat_tab_list(&mut self, p: &mut Painter<'_>, ctx: &mut Ctx<'_>, r: Rect) {
        let k = p.scale;
        kit::well(p, r);
        let inner = r.inset(kit::well_rim(p) + 2.0 * k);
        let heading =
            TextStyle::new(Family::Heading, 16.0, ctx.colours.heading()).edge(ctx.colours.edge());
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        p.list.push_clip(inner);
        p.text_in(
            &heading,
            Rect::new(inner.x + 8.0 * k, inner.y, inner.w - 8.0 * k, 26.0 * k),
            Align::Left,
            "Tabs",
        );
        let rule = 1.0_f32.max(k);
        p.fill(
            Rect::new(inner.x, inner.y + 27.0 * k, inner.w, rule),
            0x60C8_A050,
        );
        let mut y = inner.y + 32.0 * k;
        for slot in 0..CHAT_TABS {
            let row = Rect::new(inner.x, y, inner.w, 28.0 * k);
            let page = &self.options_page;
            kit::list_highlight(p, row, slot == page.chat_tab);
            let name = page.chat_tabs.0[slot].trim();
            let name = if name.is_empty() {
                crate::options::DEFAULT_TAB_NAMES[slot]
            } else {
                name
            };
            let text = Rect::new(row.x + 10.0 * k, row.y, row.w - 14.0 * k, row.h);
            // An undocked tab has a window mark at the right, its name shortened to leave room.
            let undocked = page.chat_popped_out[slot];
            let mark = Rect::new(
                text.right() - 14.0 * k,
                row.y + (row.h - 12.0 * k) / 2.0,
                14.0 * k,
                12.0 * k,
            );
            let room = if undocked {
                text.w - mark.w - 8.0 * k
            } else {
                text.w
            };
            let name = kit::middle_ellipsis(p, &label, name, room);
            p.text_in(&label, text, Align::Left, &name);
            if undocked {
                undocked_mark(p, mark, ctx.colours.heading());
                self.mark(&format!("Undocked Mark {}", slot + 1), mark);
                if ctx.over_quiet(&mark) {
                    self.tip = Some((
                        UNDOCKED.to_owned(),
                        vec!["This tab is in a window of its own.".to_owned()],
                    ));
                }
            }
            self.mark(&format!("Tab {}", slot + 1), row);
            if ctx.over(&row) && ctx.input.clicked(&row) && slot != self.options_page.chat_tab {
                self.options_page.chat_tab = slot;
                self.options_page.scroll[tab::CHAT] = 0.0;
                self.options_page.menu = None;
            }
            y += 30.0 * k;
        }
        p.list.pop_clip();
    }

    /// The chosen tab's settings, scrolled where they are taller than `r`: its name, its unread
    /// count, whether it is popped out and its opacities so, then the channels its chat window
    /// shows.
    fn chat_tab_panel(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        r: Rect,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        kit::well(p, r);
        let inner = r.inset(kit::well_rim(p) + 2.0 * k);
        let heading =
            TextStyle::new(Family::Heading, 18.4, ctx.colours.heading()).edge(ctx.colours.edge());
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let dim = label.colour(ctx.colours.dim());
        let slot = self.options_page.chat_tab.min(CHAT_TABS - 1);
        let window = crate::ui::chat::WINDOWS[slot];
        let groups = crate::ui::chat::filter_groups(window, state.era.as_ref());
        let columns = if inner.w >= 330.0 * k { 3 } else { 2 };
        let row_h = 30.0 * k;
        let lines = if slot == 0 { 6 } else { 7 } + groups.len().div_ceil(columns);
        #[allow(clippy::cast_precision_loss)]
        let content = row_h * lines as f32 + 8.0 * k;
        self.mark("list", inner);
        let offset = kit::scroll(
            p,
            ctx,
            inner,
            content,
            &mut self.options_page.scroll[tab::CHAT],
        );
        let x = inner.x + 10.0 * k;
        let w = inner.w - 20.0 * k - kit::scrollbar_width(p).unwrap_or(4.0) * k;
        let control_x = x + w * 0.5;
        let control_w = w * 0.5;
        p.list.push_clip(inner);
        let mut y = inner.y + 4.0 * k - offset;
        let title = self.options_page.chat_tabs.0[slot].trim().to_owned();
        let title = if title.is_empty() {
            crate::options::DEFAULT_TAB_NAMES[slot].to_owned()
        } else {
            title
        };
        let title = kit::middle_ellipsis(p, &heading, &title, w);
        p.text_in(&heading, Rect::new(x, y, w, row_h), Align::Left, &title);
        y += row_h;
        // Its name, in a text box.
        p.text_in(&label, Rect::new(x, y, w * 0.4, row_h), Align::Left, "Name");
        let field = Rect::new(control_x, y + 2.0 * k, control_w, 26.0 * k);
        self.mark(&format!("Name {}", slot + 1), field);
        let id = TAB_NAME_FIELD + u32::try_from(slot).unwrap_or(0);
        let kept = self.options_page.chat_tabs.0[slot].clone();
        let mut text = kept.clone();
        kit::text_box(p, ctx, field, &mut text, &mut self.typing_field, id);
        let key = crate::options::TabNames::key(slot);
        if text != kept {
            out.settings.push((key, text));
        } else if self.typing_field != id && kept.trim().is_empty() {
            // A name left blank is the tab's own again once the box lets go.
            out.settings
                .push((key, crate::options::DEFAULT_TAB_NAMES[slot].to_owned()));
        }
        y += row_h;
        let check = |y: f32| Rect::new(x, y, w, row_h);
        self.mark(
            &format!("Unread Count {}", slot + 1),
            Rect::new(x, y, 20.0 * k, row_h),
        );
        let on = self.options_page.chat_unread[slot];
        if let Some(on) = kit::check_row(p, ctx, check(y), on, &label, "Unread Count") {
            out.settings
                .push((crate::options::unread_key(slot), on.to_string()));
        }
        y += row_h;
        if slot == 0 {
            // The main tab stays docked.
            kit::checkbox_greyed(p, Rect::new(x, y, 20.0 * k, row_h), false);
            p.text_in(
                &dim,
                Rect::new(x + 28.0 * k, y, w - 28.0 * k, row_h),
                Align::Left,
                UNDOCKED,
            );
            y += row_h;
            p.text_in(
                &dim,
                Rect::new(x, y, w, row_h),
                Align::Left,
                "The main tab stays docked.",
            );
            y += row_h;
        } else {
            self.mark(
                &format!("{UNDOCKED} {}", slot + 1),
                Rect::new(x, y, 20.0 * k, row_h),
            );
            let out_now = self.options_page.chat_popped_out[slot];
            if let Some(on) = kit::check_row(p, ctx, check(y), out_now, &label, UNDOCKED) {
                self.options_page.pop_out = Some((slot, on));
            }
            y += row_h;
            for active in [true, false] {
                p.text_in(
                    &label,
                    Rect::new(x, y, w * 0.5, row_h),
                    Align::Left,
                    opacity_caption(Some(slot), active),
                );
                let control = Rect::new(control_x, y + 2.0 * k, control_w, 26.0 * k);
                self.opacity_slider(p, ctx, control, Some(slot), active, out);
                y += row_h;
            }
        }
        // The channels its chat window shows, which the server keeps: the same filter the tab's
        // own menu sets.
        p.text_in(&heading, Rect::new(x, y, w, row_h), Align::Left, "Channels");
        y += row_h;
        let filter = crate::ui::chat::window_filter(state, window);
        #[allow(clippy::cast_precision_loss)]
        let cell = w / columns as f32;
        for (i, (caption, mask)) in groups.iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let cx = x + cell * (i % columns) as f32;
            #[allow(clippy::cast_precision_loss)]
            let cy = y + row_h * (i / columns) as f32;
            let cb = Rect::new(cx, cy, cell - 6.0 * k, row_h);
            self.mark(
                &format!("{caption}@{window:x}"),
                Rect::new(cb.x, cb.y, 20.0 * k, cb.h),
            );
            let on = filter & mask == *mask;
            if let Some(on) = kit::check_row(p, ctx, cb, on, &label, caption) {
                out.requests.push(UiRequest::SetChatWindowFilter {
                    window,
                    mask: if on { filter | mask } else { filter & !mask },
                });
            }
        }
        p.list.pop_clip();
    }

    /// An opacity's slider over `control`, shown in percent: the docked window's (`None`) or a
    /// tab's popped out.
    fn opacity_slider(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        control: Rect,
        slot: Option<usize>,
        active: bool,
        out: &mut Outcome,
    ) {
        self.mark(&opacity_mark(slot, active), control);
        let value = self.options_page.chat_opacity.get(slot, active) * 100.0;
        if let Some(v) = kit::slider(p, ctx, control, value, 0.0, 100.0) {
            out.settings.push((
                crate::options::ChatOpacity::key(slot, active),
                (v / 100.0).to_string(),
            ));
        }
    }

    // -----------------------------------------------------------------------------------------
    // Client
    // -----------------------------------------------------------------------------------------

    fn client_options(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        area: Rect,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        let page_tab = self.options_page.tab;
        let mut rows = client_lines(page_tab, state);
        // The art pack heads Surfaces & Detail while the library holds one.
        if page_tab == tab::GRAPHICS
            && self
                .options_page
                .art_packs
                .as_ref()
                .is_some_and(crate::art_packs::ArtPacksView::offers_choice)
        {
            if let Some(at) = rows
                .iter()
                .position(|l| matches!(l, Line::Heading(t) if *t == sheet::SURFACES_HEADING))
            {
                rows.insert(at + 1, Line::ArtPack);
            }
        }
        // Under the scale's choices, what a larger window would offer, when there is something
        // to say.
        let scale_note = crate::scale::note(self.options_page.scale, self.options_page.window);
        if scale_note.is_some() {
            if let Some(at) = rows.iter().position(|l| matches!(l, Line::Scale)) {
                rows.insert(at + 1, Line::ScaleNote);
            }
        }
        let row_h = 34.0 * k;
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let heading =
            TextStyle::new(Family::Heading, 18.4, ctx.colours.heading()).edge(ctx.colours.edge());
        let list = Rect::new(area.x, area.y, area.w, area.h - 40.0 * k);
        #[allow(clippy::cast_precision_loss)]
        let content = row_h * rows.len() as f32;
        self.mark("list", list);
        let offset = kit::scroll(
            p,
            ctx,
            list,
            content,
            &mut self.options_page.scroll[page_tab],
        );
        p.list.push_clip(list);
        let mut y = list.y - offset;
        for line in &rows {
            if y + row_h >= list.y && y <= list.bottom() {
                match line {
                    Line::Heading(title) => {
                        p.text_in(
                            &heading,
                            Rect::new(list.x + 8.0 * k, y, list.w * 0.5, row_h),
                            Align::Left,
                            title,
                        );
                    }
                    Line::Row(row) => {
                        let at = Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h);
                        self.caption(p, ctx, at, list, row.caption, row.note, None, row.impact);
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(row.caption, control);
                        self.client_row(p, ctx, row, control, state, out);
                    }
                    Line::Notice(text) => {
                        let dim = TextStyle::new(Family::Body, 13.0, ctx.colours.dim())
                            .edge(ctx.colours.edge());
                        p.text_in(
                            &dim,
                            Rect::new(list.x + 16.0 * k, y, list.w - 32.0 * k, row_h),
                            Align::Left,
                            text,
                        );
                    }
                    Line::EffectsStatus => {
                        if let Some(status) = effects_status(state) {
                            let shown = format!("Status: {status}");
                            let at = Rect::new(list.x + 16.0 * k, y, list.w - 32.0 * k, row_h);
                            p.text_in(&label, at, Align::Left, &shown);
                            self.mark(&shown, at);
                        }
                    }
                    Line::ArtPack => {
                        self.art_pack_choice(p, ctx, Rect::new(list.x, y, list.w, row_h), list);
                    }
                    Line::Preset => {
                        let at = Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h);
                        self.caption(
                            p,
                            ctx,
                            at,
                            list,
                            fidelity::PRESET_CAPTION,
                            Some(fidelity::PRESET_NOTE),
                            None,
                            Some(Impact::Preset),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(fidelity::PRESET_CAPTION, control);
                        let in_use = self
                            .options_page
                            .preset
                            .map(fidelity::Preset)
                            .filter(|preset| preset.in_use(store::inq_value))
                            .or_else(|| fidelity::preset_in_use(store::inq_value));
                        let names_shown: Vec<&str> = fidelity::PRESET_NAMES
                            .into_iter()
                            .chain(in_use.is_none().then_some(fidelity::CUSTOM_PRESET))
                            .collect();
                        let at_choice = in_use.map_or(fidelity::PRESETS.len(), |preset| preset.0);
                        if let Some(i) = self.dropdown(
                            p,
                            ctx,
                            fidelity::PRESET_CAPTION,
                            control,
                            &names_shown,
                            at_choice,
                        ) {
                            if let Some(preset) = fidelity::PRESETS.get(i) {
                                self.options_page.preset = Some(i);
                                for (name, value) in preset.values() {
                                    set_preference(name, value, out);
                                }
                            }
                        }
                    }
                    Line::Suggested => {
                        if let Some(adapter) = state.graphics_adapter.as_ref() {
                            self.suggested_preset(p, ctx, adapter, (list, y, row_h), out);
                        }
                    }
                    Line::SuggestedFor => {
                        if let Some(adapter) = state.graphics_adapter.as_ref() {
                            let dim = TextStyle::new(Family::Body, 13.0, ctx.colours.dim())
                                .edge(ctx.colours.edge());
                            let at = Rect::new(list.x + list.w * 0.55, y, list.w * 0.42, row_h);
                            let name = adapter.short_name();
                            p.text_in(&dim, at, Align::Centre, &name);
                            self.mark(&name, at);
                        }
                    }
                    Line::WindowSize => {
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            RESOLUTION_CAPTION,
                            Some(RESOLUTION_NOTE),
                            None,
                            Some(Impact::High),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.resolution_row(p, ctx, state, control, out);
                    }
                    Line::Scale => {
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            SCALE_CAPTION,
                            Some(SCALE_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(SCALE_CAPTION, control);
                        // Auto, then the steps the window offers; a step it does not offer is
                        // left out, and the note under the row says why.
                        let steps = crate::scale::ladder(self.options_page.window);
                        let labels: Vec<String> =
                            steps.iter().map(|s| crate::scale::label(*s)).collect();
                        let names: Vec<&str> = std::iter::once(AUTOMATIC_SCALE)
                            .chain(labels.iter().map(String::as_str))
                            .collect();
                        let at = match self.options_page.scale {
                            None => Some(0),
                            Some(chosen) => steps
                                .iter()
                                .position(|s| (s - chosen).abs() < 0.01)
                                .map(|i| i + 1),
                        };
                        if let Some(i) = kit::radios(p, ctx, control, &names, at) {
                            let value = i
                                .checked_sub(1)
                                .and_then(|i| steps.get(i))
                                .map_or_else(|| "auto".to_owned(), |s| format!("{s:.2}"));
                            out.settings.push(("scale".into(), value));
                        }
                    }
                    Line::StatusStyle => {
                        use crate::ui::hud::StatusStyle;
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            STATUS_STYLE_CAPTION,
                            Some(STATUS_STYLE_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(STATUS_STYLE_CAPTION, control);
                        let names = StatusStyle::ALL.map(StatusStyle::name);
                        let at = StatusStyle::ALL
                            .iter()
                            .position(|s| *s == self.options_page.status_style)
                            .unwrap_or(0);
                        if let Some(i) =
                            self.dropdown(p, ctx, STATUS_STYLE_CAPTION, control, &names, at)
                        {
                            out.settings.push((
                                "status-bar-style".into(),
                                StatusStyle::ALL[i].word().into(),
                            ));
                        }
                    }
                    Line::WaypointStyle => {
                        use crate::ui::waypoint::WaypointStyle;
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            WAYPOINTS_CAPTION,
                            Some(WAYPOINTS_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(WAYPOINTS_CAPTION, control);
                        let names = WaypointStyle::ALL.map(WaypointStyle::name);
                        let at = WaypointStyle::ALL
                            .iter()
                            .position(|s| *s == self.options_page.waypoint_style)
                            .unwrap_or(0);
                        if let Some(i) =
                            self.dropdown(p, ctx, WAYPOINTS_CAPTION, control, &names, at)
                        {
                            out.settings
                                .push(("waypoints".into(), WaypointStyle::ALL[i].word().into()));
                        }
                    }
                    Line::AssessOnHover => {
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            ASSESS_ON_HOVER_CAPTION,
                            Some(ASSESS_ON_HOVER_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(ASSESS_ON_HOVER_CAPTION, control);
                        if let Some(on) =
                            kit::checkbox(p, ctx, control, self.options_page.assess_on_hover)
                        {
                            out.settings
                                .push(("assess-on-hover".into(), on.to_string()));
                        }
                    }
                    Line::CompareWorn => {
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            COMPARE_WORN_CAPTION,
                            Some(COMPARE_WORN_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(COMPARE_WORN_CAPTION, control);
                        if let Some(on) =
                            kit::checkbox(p, ctx, control, self.options_page.compare_worn)
                        {
                            out.settings.push(("compare-worn".into(), on.to_string()));
                        }
                    }
                    Line::EffectsEnding => {
                        use crate::ui::hud::effects_ending::EndingSoon;
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            EFFECTS_ENDING_CAPTION,
                            Some(EFFECTS_ENDING_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(EFFECTS_ENDING_CAPTION, control);
                        let names = EndingSoon::ALL.map(EndingSoon::name);
                        let at = EndingSoon::ALL
                            .iter()
                            .position(|s| *s == self.options_page.effects_ending)
                            .unwrap_or(0);
                        if let Some(i) =
                            self.dropdown(p, ctx, EFFECTS_ENDING_CAPTION, control, &names, at)
                        {
                            out.settings
                                .push(("effects-ending".into(), EndingSoon::ALL[i].word().into()));
                        }
                    }
                    &Line::CombatNumbers(i) => {
                        use crate::ui::combat_numbers::{KEYS, ROWS};
                        let (caption, note) = ROWS[i];
                        let indent = if i == 0 { 16.0 } else { 32.0 } * k;
                        let at = Rect::new(list.x + indent, y, list.w * 0.5, row_h);
                        self.caption(
                            p,
                            ctx,
                            at,
                            list,
                            caption,
                            Some(note),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(caption, control);
                        let was = self
                            .options_page
                            .combat_numbers
                            .get(KEYS[i])
                            .unwrap_or(true);
                        if let Some(on) = kit::checkbox(p, ctx, control, was) {
                            out.settings.push((KEYS[i].into(), on.to_string()));
                        }
                    }
                    Line::LowHealth => {
                        use crate::ui::low_health::LowHealthAt;
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            LOW_HEALTH_CAPTION,
                            Some(LOW_HEALTH_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(LOW_HEALTH_CAPTION, control);
                        let names = LowHealthAt::ALL.map(LowHealthAt::name);
                        let at = LowHealthAt::ALL
                            .iter()
                            .position(|a| *a == self.options_page.low_health)
                            .unwrap_or(0);
                        if let Some(i) =
                            self.dropdown(p, ctx, LOW_HEALTH_CAPTION, control, &names, at)
                        {
                            out.settings
                                .push(("low-health".into(), LowHealthAt::ALL[i].word().into()));
                        }
                    }
                    Line::DeathRecap => {
                        self.caption(
                            p,
                            ctx,
                            Rect::new(list.x + 16.0 * k, y, list.w * 0.5, row_h),
                            list,
                            DEATH_RECAP_CAPTION,
                            Some(DEATH_RECAP_NOTE),
                            None,
                            Some(Impact::None),
                        );
                        let control =
                            Rect::new(list.x + list.w * 0.55, y + 3.0 * k, list.w * 0.42, 28.0 * k);
                        self.mark(DEATH_RECAP_CAPTION, control);
                        if let Some(on) =
                            kit::checkbox(p, ctx, control, self.options_page.death_recap_opens)
                        {
                            out.settings
                                .push((crate::ui::death_recap::OPENS_KEY.into(), on.to_string()));
                        }
                    }
                    Line::ScaleNote => {
                        if let Some(text) = &scale_note {
                            let dim = TextStyle::new(Family::Body, 13.0, ctx.colours.dim())
                                .edge(ctx.colours.edge());
                            let at = Rect::new(list.x + 16.0 * k, y, list.w - 32.0 * k, row_h);
                            p.text_in(&dim, at, Align::Left, text);
                            // Marked by its words, so a run can read what the page says.
                            self.mark(text, at);
                        }
                    }
                }
            }
            y += row_h;
        }
        p.list.pop_clip();
        let defaults = Rect::new(
            area.x + 12.0 * k,
            area.bottom() - 34.0 * k,
            140.0 * k,
            30.0 * k,
        );
        if self.button(p, ctx, defaults, "Defaults", true) {
            for (name, value) in sheet::defaults(PageId::Client) {
                if sheet::topic_of_preference(name).and_then(tab_of) == Some(page_tab) {
                    set_preference(name, PrefValue::from(value), out);
                }
            }
            if page_tab == tab::INTERFACE {
                out.settings
                    .extend(crate::options::HorizonOptions::interface_defaults());
            }
        }
    }

    /// One Client page row's control, and what a change to it asks for.
    fn client_row(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        row: &Row,
        control: Rect,
        state: &GameState,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        match row.value {
            Value::Check(name) => {
                if let Some(PrefValue::Bool(stored)) = store::inq_value(name) {
                    // A box that names what stays on is ticked while its preference is off.
                    let inverted = fidelity::find(name).is_some_and(|o| o.inverted);
                    let on = stored != inverted;
                    // An effect whose prerequisite is off keeps its tick, greyed, and cannot be
                    // changed until it can draw.
                    if effect_box(row).is_some() && effect_greyed(name, state) {
                        kit::checkbox_greyed(p, control, on);
                        return;
                    }
                    if let Some(on) = kit::checkbox(p, ctx, control, on) {
                        set_preference(name, PrefValue::Bool(on != inverted), out);
                    }
                }
            }
            Value::Sound { on, volume } => {
                // The sound's switch is "on" when the preference says the sound is on.
                if let Some(PrefValue::Bool(lit)) = store::inq_value(on) {
                    let cb = Rect::new(control.x, control.y, 28.0 * k, control.h);
                    if let Some(lit) = kit::checkbox(p, ctx, cb, lit) {
                        set_preference(on, PrefValue::Bool(lit), out);
                    }
                }
                if let Some(PrefValue::Float(v)) = store::inq_value(volume) {
                    let s = Rect::new(
                        control.x + 36.0 * k,
                        control.y,
                        control.w - 36.0 * k,
                        control.h,
                    );
                    if let Some(v) = kit::slider(p, ctx, s, v, 0.0, 1.0) {
                        set_preference(volume, PrefValue::Float(v), out);
                    }
                }
            }
            Value::Slider(name) => {
                let (lo, hi) = self.range_of(name);
                match store::inq_value(name) {
                    Some(PrefValue::Float(v)) => {
                        if let Some(v) = kit::slider(p, ctx, control, v, lo, hi) {
                            set_preference(name, PrefValue::Float(v), out);
                        }
                    }
                    Some(PrefValue::Int(v)) => {
                        #[allow(clippy::cast_precision_loss)]
                        let f = v as f32;
                        if let Some(f) = kit::slider(p, ctx, control, f, lo, hi) {
                            let v = pyreal_primitives::num::to_i32(f.round());
                            set_preference(name, PrefValue::Int(v), out);
                        }
                    }
                    _ => {}
                }
            }
            Value::Menu(name) => {
                let Some(PrefValue::Int(v)) = store::inq_value(name) else {
                    return;
                };
                let choices = self.choices_of(name);
                if choices.is_empty() {
                    return;
                }
                let mut names: Vec<&str> = choices.iter().map(|(_, n)| n.as_str()).collect();
                // A value saved off the menu's choices shows as Custom.
                let at = choices
                    .iter()
                    .position(|(cv, _)| *cv == v)
                    .unwrap_or_else(|| {
                        names.push(fidelity::CUSTOM_PRESET);
                        names.len() - 1
                    });
                if let Some(i) = self.dropdown(p, ctx, name, control, &names, at) {
                    if let Some((value, _)) = choices.get(i) {
                        set_preference(name, PrefValue::Int(*value), out);
                    }
                }
            }
            _ => {}
        }
    }

    /// A row's caption in `at` with an "i" mark after it, where it has a tooltip: `note`, then
    /// `extra`, then what it costs, shown while the pointer is over either inside `list`.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn caption(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        at: Rect,
        list: Rect,
        caption: &str,
        note: Option<&str>,
        extra: Option<&str>,
        impact: Option<Impact>,
    ) {
        let k = p.scale;
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        p.text_in(&label, at, Align::Left, caption);
        let lines: Vec<String> = note
            .into_iter()
            .chain(extra)
            .chain(impact.map(Impact::line))
            .map(str::to_owned)
            .collect();
        if lines.is_empty() {
            return;
        }
        let x = at.x + p.measure(&label, caption) + 13.0 * k;
        let on_mark = kit::info_mark(p, ctx, x, at.y + at.h / 2.0);
        let (mx, my) = ctx.input.mouse;
        let shown = list.contains(mx, my);
        let on_caption = at.intersect(&list).is_some_and(|a| ctx.over(&a));
        // Drawn after every row, over the rows under it.
        if shown && (on_mark || on_caption) {
            self.tip = Some((caption.to_owned(), lines));
        }
    }

    /// A slider's ends: the registered preference's, else the shared table's.
    fn range_of(&self, name: &str) -> (f32, f32) {
        self.options
            .iter()
            .find(|o| o.name == name)
            .and_then(|o| o.range)
            .unwrap_or_else(|| sheet::preference_range(name))
    }

    /// A menu's choices: the registered preference's, in the game's words, else the store's own
    /// list (the display's modes, the interface choice).
    fn choices_of(&self, name: &str) -> Vec<(i32, String)> {
        if let Some(o) = self.options.iter().find(|o| o.name == name) {
            if !o.choices.is_empty() {
                return o.choices.clone();
            }
        }
        store::choice_rows(name)
            .unwrap_or_default()
            .into_iter()
            .map(|c| (c.value, store::choice_caption(&c.label).to_owned()))
            .collect()
    }

    // -----------------------------------------------------------------------------------------
    // Key bindings
    // -----------------------------------------------------------------------------------------

    fn key_bindings(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        state: &GameState,
        area: Rect,
        out: &mut Outcome,
    ) {
        let k = p.scale;
        let label = TextStyle::new(Family::Body, 13.0, ctx.colours.text()).edge(ctx.colours.edge());
        let dim = TextStyle::new(Family::Body, 12.0, ctx.colours.dim()).edge(ctx.colours.edge());
        let Some(view) = state.key_bindings.as_ref() else {
            p.text(
                &dim,
                area.x + 8.0 * k,
                area.y + 8.0 * k,
                "The key bindings are not loaded.",
            );
            return;
        };
        // The groups the rows fall in, in their order.
        let groups: Vec<usize> = (0..KEY_GROUPS.len())
            .filter(|g| view.rows.iter().any(|r| r.group == *g))
            .collect();
        if groups.is_empty() {
            return;
        }
        let names: Vec<&str> = groups.iter().map(|g| KEY_GROUPS[*g]).collect();
        let at = groups
            .iter()
            .position(|g| *g == self.options_page.key_group)
            .unwrap_or(0);
        let picker = Rect::new(area.x + 8.0 * k, area.y, 260.0 * k, 28.0 * k);
        self.mark("Key Group", picker);
        if let Some(i) = self.dropdown(p, ctx, "Key Group", picker, &names, at) {
            self.options_page.key_group = groups[i];
            self.options_page.scroll[tab::KEYS] = 0.0;
        } else {
            self.options_page.key_group = groups[at];
        }
        let group = self.options_page.key_group;
        let rows: Vec<_> = view.rows.iter().filter(|r| r.group == group).collect();
        let row_h = 30.0 * k;
        let list = Rect::new(area.x, area.y + 36.0 * k, area.w, area.h - 80.0 * k);
        #[allow(clippy::cast_precision_loss)]
        let content = row_h * rows.len() as f32;
        self.mark("list", list);
        let offset = kit::scroll(
            p,
            ctx,
            list,
            content,
            &mut self.options_page.scroll[tab::KEYS],
        );
        p.list.push_clip(list);
        let mut y = list.y - offset;
        let key_w = (list.w * 0.55 - 16.0 * k) / 3.0;
        let capturing = view.capture.is_some();
        for row in rows {
            if y + row_h >= list.y && y <= list.bottom() {
                let style = if row.changed { &label } else { &dim };
                p.text_in(
                    style,
                    Rect::new(list.x + 12.0 * k, y, list.w * 0.42, row_h),
                    Align::Left,
                    &row.caption,
                );
                for slot in 0..KEY_SLOTS {
                    let r = Rect::new(
                        list.x
                            + list.w * 0.44
                            + (key_w + 4.0 * k) * f32::from(u8::try_from(slot).unwrap_or(0)),
                        y + 2.0 * k,
                        key_w,
                        row_h - 4.0 * k,
                    );
                    self.mark(&format!("{}#{slot}", row.caption), r);
                    let name = row.keys.get(slot).map_or("", String::as_str);
                    if self.button(p, ctx, r, name, !capturing) {
                        out.key_requests.push(KeyRequest::Capture {
                            map: row.map,
                            action: row.action,
                            slot: (slot < row.keys.len()).then_some(slot),
                        });
                    }
                    // A right click takes the key off the action.
                    if !capturing
                        && slot < row.keys.len()
                        && ctx.input.hover(&r)
                        && ctx.input.pressed[1]
                    {
                        ctx.input.pressed[1] = false;
                        out.key_requests.push(KeyRequest::Clear {
                            map: row.map,
                            action: row.action,
                            slot,
                        });
                    }
                }
            }
            y += row_h;
        }
        p.list.pop_clip();
        let defaults = Rect::new(
            area.x + 12.0 * k,
            area.bottom() - 34.0 * k,
            180.0 * k,
            30.0 * k,
        );
        if self.button(p, ctx, defaults, "Restore Defaults", !capturing) {
            out.key_requests.push(KeyRequest::RestoreDefaults);
        }
        if let Some(why) = &view.refused {
            p.text_in(
                &dim,
                Rect::new(
                    defaults.right() + 12.0 * k,
                    defaults.y,
                    area.w - 220.0 * k,
                    defaults.h,
                ),
                Align::Left,
                why,
            );
        }
    }

    // -----------------------------------------------------------------------------------------
    // Controls
    // -----------------------------------------------------------------------------------------

    /// The camera: how the movement keys move the character, which way the pointer turns it, its
    /// speeds and limits, and how quickly it comes round behind the character; then the pad.
    fn controls_options(
        &mut self,
        p: &mut Painter<'_>,
        ctx: &mut Ctx<'_>,
        area: Rect,
        out: &mut Outcome,
    ) {
        use pyreal_client_runtime::orbit::MovementMode;
        let k = p.scale;
        let label = TextStyle::new(Family::Body, 14.0, ctx.colours.text()).edge(ctx.colours.edge());
        let row_h = 28.0 * k;
        let row = |i: f32| {
            let y = area.y + 8.0 * k + i * row_h;
            (
                Rect::new(area.x + 16.0 * k, y, area.w * 0.5, row_h),
                Rect::new(area.x + area.w * 0.55, y + 2.0 * k, area.w * 0.42, 26.0 * k),
            )
        };
        let orbit = self.options_page.orbit;
        let (l, c) = row(0.0);
        self.mark("Movement", c);
        p.text_in(&label, l, Align::Left, "Movement");
        let schemes = [MovementMode::Camera, MovementMode::Character];
        let at = schemes
            .iter()
            .position(|m| *m == orbit.movement)
            .unwrap_or(0);
        let names = ["Camera-based", "Character-based"];
        if let Some(i) = self.dropdown(p, ctx, "Movement", c, &names, at) {
            out.settings.push((
                "movement".into(),
                crate::options::movement_word(schemes[i]).into(),
            ));
        }
        for (i, (caption, name, on)) in [
            ("Reverse Horizontal Turning", "reverse-x", orbit.reverse_x),
            ("Reverse Vertical Turning", "reverse-y", orbit.reverse_y),
            ("Sidestep Instead of Running", "sidestep", orbit.sidestep),
        ]
        .into_iter()
        .enumerate()
        {
            #[allow(clippy::cast_precision_loss)]
            let (l, c) = row(1.0 + i as f32);
            self.mark(caption, c);
            p.text_in(&label, l, Align::Left, caption);
            if let Some(v) = kit::checkbox(p, ctx, c, on) {
                out.settings.push((name.into(), v.to_string()));
            }
        }
        // The camera's own speeds and limits, each a slider over its range, its value beside it.
        {
            use pyreal_client_runtime::orbit::limits;
            let value_style =
                TextStyle::new(Family::Body, 13.0, ctx.colours.text()).edge(ctx.colours.edge());
            let sliders: [CameraSlider; 6] = [
                (
                    "Mouse Turning Speed",
                    "mouse-turn",
                    orbit.mouse_turn,
                    limits::MOUSE_TURN,
                    |v| format!("{:.0}%", v / 0.005 * 100.0),
                    false,
                ),
                (
                    "Key Turning Speed",
                    "key-turn",
                    orbit.key_turn,
                    limits::KEY_TURN,
                    |v| format!("{:.0}%", v / 1.6 * 100.0),
                    false,
                ),
                (
                    "Lowest Tilt",
                    "tilt-min",
                    orbit.pitch_min,
                    limits::PITCH_MIN,
                    |v| format!("{:.0}°", v.to_degrees()),
                    false,
                ),
                (
                    "Highest Tilt",
                    "tilt-max",
                    orbit.pitch_max,
                    limits::PITCH_MAX,
                    |v| format!("{:.0}°", v.to_degrees()),
                    false,
                ),
                (
                    "Camera Height",
                    "camera-height",
                    orbit.height,
                    limits::HEIGHT,
                    |v| format!("{v:+.1} m"),
                    false,
                ),
                // The time it takes, as a speed: quicker to the right, at once at the right end.
                (
                    "Camera Recentre Speed",
                    "camera-recentre",
                    orbit.recentre,
                    limits::RECENTRE,
                    |v| {
                        if v < 0.005 {
                            "Instant".to_owned()
                        } else {
                            format!("{v:.2} s")
                        }
                    },
                    true,
                ),
            ];
            for (i, (caption, name, v, (lo, hi), show, quicker_right)) in
                sliders.into_iter().enumerate()
            {
                #[allow(clippy::cast_precision_loss)]
                let (l, c) = row(4.0 + i as f32);
                self.mark(caption, c);
                p.text_in(&label, l, Align::Left, caption);
                let track = Rect::new(c.x, c.y, c.w - 64.0 * k, c.h);
                let flip = |t: f32| if quicker_right { 1.0 - t } else { t };
                if let Some(t) = kit::track_slider(p, ctx, track, flip((v - lo) / (hi - lo))) {
                    out.settings
                        .push((name.into(), (lo + flip(t) * (hi - lo)).to_string()));
                }
                p.text_in(
                    &value_style,
                    Rect::new(track.right() + 8.0 * k, c.y, 56.0 * k, c.h),
                    Align::Right,
                    &show(v),
                );
            }
        }
        // Whether the camera leans with the ground: the profile's own setting, which the other
        // interfaces' cameras follow too.
        let (l, c) = row(10.0);
        self.mark(ALIGN_TO_SLOPE, c);
        p.text_in(&label, l, Align::Left, ALIGN_TO_SLOPE);
        let slope = pyreal_client_contract::options::names::CAMERA_ALIGN_TO_SLOPE;
        if let Some(PrefValue::Bool(on)) = store::inq_value(slope) {
            if let Some(on) = kit::checkbox(p, ctx, c, on) {
                set_preference(slope, PrefValue::Bool(on), out);
            }
        }
        // The minimap: north up (the arrow showing the character's facing), or turning with them.
        let (l, c) = row(11.0);
        self.mark("Lock Minimap North", c);
        p.text_in(&label, l, Align::Left, "Lock Minimap North");
        if let Some(v) = kit::checkbox(p, ctx, c, !self.options_page.minimap_rotates) {
            out.settings
                .push(("minimap-rotates".into(), (!v).to_string()));
        }
        // The pad, under a heading of its own.
        let heading =
            TextStyle::new(Family::Heading, 18.4, ctx.colours.heading()).edge(ctx.colours.edge());
        let (l, _) = row(12.2);
        p.text_in(&heading, l, Align::Left, "Gamepad (Experimental)");
        let pad = self.options_page.pad;
        let (l, c) = row(13.2);
        self.mark("Gamepad Mode", c);
        p.text_in(&label, l, Align::Left, "Gamepad Mode");
        if let Some(v) = kit::checkbox(p, ctx, c, pad.enabled) {
            out.settings.push(("gamepad".into(), v.to_string()));
        }
        // Ticked with no pad connected, the box says why nothing has changed.
        if pad.enabled && !ctx.input.pad.connected {
            let dim = label.colour(ctx.colours.dim());
            let side = (p.art.palette().check_side * k).round() + 10.0 * k;
            let at = Rect::new(c.x + side, c.y, c.w - side, c.h);
            self.mark(NO_PAD, at);
            p.text_in(&dim, at, Align::Left, NO_PAD);
        }
        {
            let (l, c) = row(14.2);
            self.mark("Movement in Gamepad Mode", c);
            p.text_in(&label, l, Align::Left, "Movement in Gamepad Mode");
            let schemes = [MovementMode::Camera, MovementMode::Character];
            let at = schemes.iter().position(|m| *m == pad.movement).unwrap_or(0);
            let names = ["Camera-based", "Character-based"];
            if let Some(i) = self.dropdown(p, ctx, "Movement in Gamepad Mode", c, &names, at) {
                out.settings.push((
                    "gamepad-movement".into(),
                    crate::options::movement_word(schemes[i]).into(),
                ));
            }
        }
        for (i, (caption, name, value, (lo, hi))) in [
            (
                "Stick Dead Zone",
                "gamepad-dead-zone",
                pad.dead_zone,
                crate::pad::DEAD_ZONE_RANGE,
            ),
            (
                "Camera Speed",
                "gamepad-camera-speed",
                pad.camera_speed,
                crate::pad::CAMERA_SPEED_RANGE,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            #[allow(clippy::cast_precision_loss)]
            let (l, c) = row(15.2 + i as f32);
            self.mark(caption, c);
            p.text_in(&label, l, Align::Left, caption);
            if let Some(v) = kit::slider(p, ctx, c, value, lo, hi) {
                out.settings.push((name.into(), format!("{v:.2}")));
            }
        }
    }
}

/// A camera setting's slider: its caption, its settings name, its value, its range, how its
/// value is shown beside it, and whether its value runs the other way, from the top of its range
/// at the left (a time shown as a speed).
type CameraSlider = (
    &'static str,
    &'static str,
    f32,
    (f32, f32),
    fn(f32) -> String,
    bool,
);

/// A line of a page: a heading, or a row under it.
#[derive(Debug, Clone, Copy)]
enum Line {
    Heading(&'static str),
    /// The experimental effects' quality presets.
    Preset,
    /// The preset suggested for the graphics card, and a button that sets it.
    Suggested,
    /// The graphics card's name, under the suggested preset's button.
    SuggestedFor,
    Row(&'static Row),
    /// A line of plain words under a heading or a row: the experimental effects' warning, or why
    /// an effect's box is greyed.
    Notice(&'static str),
    /// Where the experimental effects stand on the device, when there is something to say.
    EffectsStatus,
    /// The Resolution row: the window's size, from a list or by its edges.
    WindowSize,
    /// This interface's scale, under the window's size.
    Scale,
    /// What the vitals' bars read.
    StatusStyle,
    /// Where the way to a waypoint is shown.
    WaypointStyle,
    /// Whether resting the pointer on an item assesses it.
    AssessOnHover,
    /// Whether item details compare with what is worn without Shift held.
    CompareWorn,
    /// How long before its end an effect shows on the HUD.
    EffectsEnding,
    /// A combat numbers switch: all of them, then outgoing, incoming and healing.
    CombatNumbers(usize),
    /// How low health falls before the low health warning shows.
    LowHealth,
    /// Whether the Journal opens at its Deaths tab on a death.
    DeathRecap,
    /// Under the scale, which scales a larger window would offer, or why the one chosen is not
    /// the one drawn.
    ScaleNote,
    /// The pack drawn, first under Surfaces & Detail while the library holds one.
    ArtPack,
}

/// The caption of an opacity's row: the docked window's, or a tab's popped out.
const fn opacity_caption(slot: Option<usize>, active: bool) -> &'static str {
    match (slot, active) {
        (None, true) => "Active Opacity",
        (None, false) => "Inactive Opacity",
        (Some(_), true) => "Undocked Opacity (Active)",
        (Some(_), false) => "Undocked Opacity (Inactive)",
    }
}

/// What an opacity's slider is marked by: its caption, and a popped-out tab's number after it.
fn opacity_mark(slot: Option<usize>, active: bool) -> String {
    let caption = opacity_caption(slot, active);
    slot.map_or_else(|| caption.to_owned(), |s| format!("{caption} {}", s + 1))
}

/// The caption of a tab's box that puts it in a window of its own.
const UNDOCKED: &str = "Undocked";

/// A small window standing out from another behind it over `r`: the Chat page's mark for an
/// undocked tab.
fn undocked_mark(p: &mut Painter<'_>, r: Rect, colour: u32) {
    let k = p.scale;
    let line = 1.0_f32.max(k);
    let (w, h) = (r.w * 0.7, r.h * 0.68);
    let back = Rect::new(r.x, r.bottom() - h, w, h);
    let front = Rect::new(r.right() - w, r.y, w, h);
    p.outline(back, line, crate::draw::with_alpha(colour, 0.55));
    p.fill(front, 0xFF14_1A1E);
    p.outline(front, line, colour);
    p.fill(Rect::new(front.x, front.y, front.w, 2.5 * k), colour);
}

/// How many tabs the log window has: the game's five chat windows.
const CHAT_TABS: usize = 5;

/// The id of the first tab name's text box; the others follow it.
const TAB_NAME_FIELD: u32 = 90;

/// The game's settings this interface leaves off its pages: what its own HUD, camera and chat
/// do their own way, so the setting would change nothing here.
const HIDDEN_ROWS: [&str; 10] = [
    "Keep Combat Targets in View",
    "Vivid Targeting Indicator",
    "Display Tooltips",
    "Show Coordinates By the Radar",
    "Side By Side Vitals",
    "Display Spell Durations",
    "Stay in Chat Mode After Sending a Message",
    "Chat Font",
    "Chat Font Size",
    "Advanced Combat Interface",
];

/// Full Screen's caption: on a Mac the window's own button makes it full screen, and the page
/// leaves the box off.
const FULL_SCREEN: &str = "Full Screen";

/// The game camera's heading; this interface has its own camera, with its own settings. The one
/// setting under it this camera follows, [`ALIGN_TO_SLOPE`], is on the Controls page.
const HIDDEN_HEADINGS: [&str; 1] = ["Camera and Mouse"];

/// The caption of the Controls page's box for the profile's Align Camera to Slope, as the game
/// camera's own heading captions it.
const ALIGN_TO_SLOPE: &str = "Align Camera to Slope";

/// Beside the ticked Gamepad Mode box while no pad is connected.
pub const NO_PAD: &str = "No controller is connected.";

/// Whether this interface leaves `row` off its pages: a row of [`HIDDEN_ROWS`], or a chat window's
/// opacity, which its chat does not draw with.
pub(crate) fn hidden_row(row: &Row) -> bool {
    HIDDEN_ROWS.contains(&row.caption)
        || matches!(row.value, Value::Opacity(_))
        || (cfg!(target_os = "macos") && row.caption == FULL_SCREEN)
}

/// Whether a world speaking the November 1999 client's protocol keeps what the row changes: of
/// the character's options, those [`option_on_1999_wire`] names.
pub(crate) fn row_on_1999_wire(row: &Row) -> bool {
    match row.value {
        Value::Option(o) => option_on_1999_wire(o),
        Value::Bit { .. } => false,
        _ => true,
    }
}

/// Whether a character's option is one of the twelve the 1999 options word has.
pub(crate) fn option_on_1999_wire(o: pyreal_client_contract::view::PlayerOption) -> bool {
    use pyreal_client_contract::view::PlayerOption as O;
    matches!(
        o,
        O::AutoRepeatAttack
            | O::IgnoreAllegianceRequests
            | O::IgnoreFellowshipRequests
            | O::AllowGive
            | O::ViewCombatTarget
            | O::ShowTooltips
            | O::UseDeception
            | O::ToggleRun
            | O::StayInChatMode
            | O::AdvancedCombatUI
            | O::AutoTarget
            | O::VividTargetingIndicator
    )
}

/// The tab a Client page topic is shown on.
const fn tab_of(topic: sheet::Topic) -> Option<usize> {
    match topic {
        sheet::Topic::Sound => Some(tab::SOUND),
        sheet::Topic::Interface => Some(tab::INTERFACE),
        sheet::Topic::Graphics => Some(tab::GRAPHICS),
        // The game camera's heading is hidden: this interface has its own camera.
        sheet::Topic::Camera => None,
    }
}

/// The heading over the HUD's own settings, under the windows' on the Interface tab.
const HUD_HEADING: &str = "HUD";

/// The Interface, Graphics or Sound tab's lines.
fn client_lines(tab_at: usize, state: &GameState) -> Vec<Line> {
    sheet_lines(PageId::Client, state)
        .into_iter()
        .filter(|(t, _)| *t == tab_at)
        .map(|(_, l)| l)
        .collect()
}

/// A page's headings and rows as this interface shows them, leaving out what the world's era does
/// not have and what this interface does its own way.
fn sheet_lines(page: PageId, state: &GameState) -> Vec<(usize, Line)> {
    let mut out = Vec::new();
    for (heading, rows) in sheet::headings_for(page) {
        if HIDDEN_HEADINGS.contains(&heading.title) {
            continue;
        }
        let rows: Vec<_> = rows
            .into_iter()
            .filter(|r| r.needs.met(state.era.as_ref()) && !hidden_row(r))
            .filter(|r| !state.wire_1999 || row_on_1999_wire(r))
            .filter(|r| !effect_left_out(r, state))
            .collect();
        if rows.is_empty() {
            continue;
        }
        let Some(at) = tab_of(sheet::topic(heading.title)) else {
            continue;
        };
        let mut push = |line| out.push((at, line));
        push(Line::Heading(heading.title));
        match heading.title {
            // The interface's scale opens the Interface tab.
            sheet::WINDOWS_HEADING => push(Line::Scale),
            // The window's size, which its own edges set, opens the Graphics tab.
            sheet::SCREEN_HEADING => push(Line::WindowSize),
            // The presets lead the Quality heading, with what stops the effects when something
            // does.
            sheet::QUALITY_HEADING => {
                push(Line::Preset);
                if state.graphics_adapter.is_some() {
                    push(Line::Suggested);
                    push(Line::SuggestedFor);
                }
                if effects_status(state).is_some() {
                    push(Line::EffectsStatus);
                }
            }
            _ => {}
        }
        for row in rows {
            push(Line::Row(row));
            if let Some(why) = effect_box(row)
                .filter(|_| effects(state).offered())
                .and_then(|name| effect_blocked(name, state))
            {
                push(Line::Notice(why.reason()));
            }
        }
        if heading.title == sheet::WINDOWS_HEADING {
            for line in [
                Line::AssessOnHover,
                Line::CompareWorn,
                Line::DeathRecap,
                Line::Heading(HUD_HEADING),
                Line::StatusStyle,
                Line::EffectsEnding,
                Line::LowHealth,
                Line::WaypointStyle,
            ]
            .into_iter()
            .chain((0..4).map(Line::CombatNumbers))
            {
                push(line);
            }
        }
    }
    out
}

/// Whether the page leaves `row` out: another box's choice makes the effect mean nothing, or the
/// render scale is not Dynamic, whose frame rate or Safe Arrival it is.
fn effect_left_out(row: &Row, state: &GameState) -> bool {
    let dynamic = i32::try_from(pyreal_client_contract::options::render_scale::DYNAMIC)
        .ok()
        .map(PrefValue::Int);
    let unasked = matches!(
        row.preference(),
        Some(names::fidelity::DYNAMIC_RESOLUTION | names::fidelity::SAFE_ARRIVAL)
    ) && store::inq_value(names::fidelity::RENDER_SCALE) != dynamic;
    unasked
        || effect_box(row)
            .and_then(|name| effect_blocked(name, state))
            .is_some_and(fidelity::Blocked::hides_the_row)
}

/// The preference of `row` when it is one of the experimental effects' boxes or menus.
fn effect_box(row: &Row) -> Option<&'static str> {
    match row.value {
        Value::Check(name) if fidelity::find(name).is_some() => Some(name),
        Value::Menu(name) if fidelity::is_a_menu(name) => Some(name),
        _ => None,
    }
}

/// Whether the box `name` is ticked, or the menu `name` is off its first choice.
fn ticked(name: &str) -> bool {
    match store::inq_value(name) {
        Some(PrefValue::Bool(on)) => on,
        Some(PrefValue::Int(choice)) => choice != 0,
        _ => false,
    }
}

/// Why the effect `name` draws nothing however it is ticked: what it needs is off, or the
/// device does not trace rays.
fn effect_blocked(name: &str, state: &GameState) -> Option<fidelity::Blocked> {
    fidelity::blocked(name, ticked, state.hifi.rays)
}

/// Whether the effect's box `name` is shown greyed, its tick kept but not changeable: the effects
/// are not offered here, or what the effect needs is off.
fn effect_greyed(name: &str, state: &GameState) -> bool {
    !effects(state).offered() || effect_blocked(name, state).is_some()
}

/// Where the experimental effects stand on the device.
fn effects(state: &GameState) -> fidelity::Availability {
    state.hifi.clone()
}

/// The effects' status line, when something stops them.
fn effects_status(state: &GameState) -> Option<String> {
    let a = effects(state);
    if a.active && a.failed.is_none() {
        return None;
    }
    a.status(fidelity::OPTIONS.iter().any(|o| ticked(o.name)))
}

/// Set a profile preference: shown at once, applied and kept by the game's own preference chain.
fn set_preference(name: &'static str, value: PrefValue, out: &mut Outcome) {
    store::set_value(name, value.clone());
    out.requests.push(UiRequest::SetPreference(name, value));
}

#[cfg(test)]
mod hidden_tests {
    use super::*;

    #[test]
    fn a_1999_world_shows_the_twelve_options_its_word_has_and_the_local_settings() {
        let pages = [PageId::Character, PageId::Chat, PageId::Client];
        let option_rows: Vec<&Row> = pages
            .iter()
            .flat_map(|&p| sheet::rows_for(p))
            .filter(|r| matches!(r.value, Value::Option(_)))
            .collect();
        let kept = option_rows.iter().filter(|r| row_on_1999_wire(r)).count();
        assert!(kept <= 12, "{kept}");
        assert!(kept >= 10, "the sheet names most of the twelve: {kept}");
        assert!(option_on_1999_wire(
            pyreal_client_contract::view::PlayerOption::VividTargetingIndicator
        ));
        assert!(!option_on_1999_wire(
            pyreal_client_contract::view::PlayerOption::PersistentAtDay
        ));
        let local = sheet::rows_for(PageId::Client).find(|r| matches!(r.value, Value::Check(_)));
        assert!(
            local.is_none_or(row_on_1999_wire),
            "a profile preference stays"
        );
    }

    #[test]
    fn every_setting_left_off_is_one_the_pages_have_so_none_comes_back_renamed() {
        let pages = [PageId::Character, PageId::Chat, PageId::Client];
        for caption in HIDDEN_ROWS {
            assert!(
                pages
                    .iter()
                    .flat_map(|p| sheet::rows_for(*p))
                    .any(|r| r.caption == caption),
                "{caption}"
            );
        }
        for title in HIDDEN_HEADINGS {
            assert!(
                pages
                    .iter()
                    .flat_map(|p| sheet::headings_for(*p))
                    .any(|(h, _)| h.title == title),
                "{title}"
            );
        }
        // The one camera setting brought onto the Controls page keeps the sheet's caption.
        let slope = pyreal_client_contract::options::names::CAMERA_ALIGN_TO_SLOPE;
        assert!(sheet::rows_for(PageId::Client)
            .any(|r| r.value == Value::Check(slope) && r.caption == ALIGN_TO_SLOPE));
    }
}
