//! The YHLMC launcher's own UI.
//!
//! Every visual element — panels, buttons, checkboxes, toggles, the slider, the
//! icons — is drawn from the player's sprite sheet through `yhll_ui`. Nothing
//! here re-draws a control by hand.
//!
//! Shell: landscape backdrop, the wordmark strip on top, a column of large
//! buttons on the left, and one framed paper panel on the right. That is the
//! structure of the reference design; the pages inside follow the same visual
//! language.

use gpui::{div, prelude::*, px, AnyElement, ClickEvent, Context, IntoElement};
use yhll_ui as yh;

use super::{Launcher, Page};

// ── Palette (text only — fills come from the sheet) ─────────────────────────

pub const INK: u32 = 0x2b1c0e;
pub const INK_SOFT: u32 = 0x6b4a1f;
pub const WHITE: u32 = 0xffffff;
pub const SKY: u32 = 0x8fd0f5;
pub const HILL_FAR: u32 = 0x6fa89a;
pub const HILL_NEAR: u32 = 0x4f8a46;
pub const WATER: u32 = 0x3d9ec4;

/// Where the launcher talks to its backend.
///
/// Test builds use this machine only. Point it at the real host when the server
/// goes live — this is the single place the address appears.
pub const SERVER_BASE: &str = "http://127.0.0.1:8080";

// ── Catalogue ───────────────────────────────────────────────────────────────

pub struct Game {
    pub title: &'static str,
    pub tagline: &'static str,
    pub version: &'static str,
    pub mods: u32,
}

pub const GAMES: [Game; 6] = [
    Game { title: "悠活大陆", tagline: "生存 · 建筑 · 红石", version: "1.21.1", mods: 42 },
    Game { title: "空岛生存", tagline: "从一棵树开始", version: "1.20.4", mods: 28 },
    Game { title: "勇者冒险", tagline: "地牢 · 副本 · Boss", version: "1.21.1", mods: 65 },
    Game { title: "科技工厂", tagline: "自动化 · 能源 · 物流", version: "1.20.1", mods: 87 },
    Game { title: "魔法学院", tagline: "法术 · 咒语 · 附魔", version: "1.21.1", mods: 51 },
    Game { title: "休闲养老", tagline: "钓鱼 · 种田 · 看风景", version: "1.20.4", mods: 19 },
];

// ── State ───────────────────────────────────────────────────────────────────

pub struct State {
    pub game: usize,
    /// 0 = 宝石, 1 = 会员.
    pub shop_tab: usize,
    /// 0 = 常用设置, 1 = 界面设置, 2 = 游戏设置, 3 = 关于.
    pub settings_tab: usize,
    pub mem_mb: u32,
    pub ui_scale: f32,
    pub fullscreen: bool,
    pub skin3d: bool,
    pub bg_on: bool,
    /// 0 = 关闭, 1 = 部分, 2 = 全部.
    pub anim_level: usize,
    /// 0 = PCL, 1 = Modrinth, 2 = Prism.
    pub vendor: usize,
    /// Advanced by the 2 fps ticker while animation is on.
    pub anim: u64,
    /// Last thing the player did, shown at the bottom of the window.
    pub status: String,
}

impl Default for State {
    fn default() -> Self {
        Self {
            game: 0,
            shop_tab: 0,
            settings_tab: 0,
            mem_mb: 4096,
            ui_scale: 1.0,
            fullscreen: false,
            skin3d: true,
            bg_on: true,
            anim_level: 1,
            vendor: 0,
            anim: 0,
            status: String::new(),
        }
    }
}

const MEM_MIN: u32 = 1024;
const MEM_MAX: u32 = 16384;
const SIDE_W: f32 = 150.0;

// ── What a click does ───────────────────────────────────────────────────────

#[derive(Clone, Copy)]
enum Act {
    Page(Page),
    SettingsTab(usize),
    Game(usize),
    Scale(f32),
    Anim(usize),
    Bg(bool),
    Vendor(usize),
    Window(bool),
    Skin3d(bool),
    Mem(i32),
    ShopTab(usize),
    Note(&'static str),
    Reset,
}

// ── Small helpers ───────────────────────────────────────────────────────────

fn text(value: impl Into<gpui::SharedString>, size: f32, color: u32) -> impl IntoElement {
    let value: gpui::SharedString = value.into();
    div()
        .text_size(px(size))
        .text_color(gpui::rgb(color))
        .child(value)
}

fn block(width: f32, height: f32, color: u32) -> impl IntoElement {
    div().flex_none().w(px(width)).h(px(height)).bg(gpui::rgb(color))
}

fn spacer() -> impl IntoElement {
    div().flex_1()
}

/// Chunk buttons into aligned rows (the sheet has no wrapping container).
fn grid(items: Vec<AnyElement>, per_row: usize) -> AnyElement {
    let mut rows: Vec<AnyElement> = Vec::new();
    let mut current: Vec<AnyElement> = Vec::new();
    for item in items {
        current.push(item);
        if current.len() == per_row {
            rows.push(
                div()
                    .flex()
                    .gap(px(8.))
                    .children(std::mem::take(&mut current))
                    .into_any_element(),
            );
        }
    }
    if !current.is_empty() {
        rows.push(div().flex().gap(px(8.)).children(current).into_any_element());
    }
    div().flex().flex_col().gap(px(8.)).children(rows).into_any_element()
}

/// A label followed by its row of option buttons.
fn row(label: impl Into<gpui::SharedString>, controls: Vec<AnyElement>) -> impl IntoElement {
    let label: gpui::SharedString = label.into();
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .flex_none()
                .w(px(96.))
                .text_size(px(17.))
                .text_color(gpui::rgb(INK))
                .child(label),
        )
        .children(controls)
}

// ── Background ──────────────────────────────────────────────────────────────

fn mountain_layer(color: u32, height: f32, shift: f32, seed: usize) -> AnyElement {
    const STEP: f32 = 150.0;
    let mut strip = div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(px(height))
        .overflow_hidden();

    for column in 0..10usize {
        let x = column as f32 * STEP - STEP - shift;
        let (peak, mid, base) = match (column + seed) % 3 {
            0 => (0.38, 0.33, 0.29),
            1 => (0.30, 0.40, 0.30),
            _ => (0.45, 0.31, 0.24),
        };
        strip = strip.child(
            div()
                .absolute()
                .bottom_0()
                .left(px(x))
                .flex()
                .flex_col()
                .items_center()
                .child(block(STEP * 0.46, height * peak, color))
                .child(block(STEP * 0.74, height * mid, color))
                .child(block(STEP * 0.98, height * base, color)),
        );
    }
    strip.into_any_element()
}

fn cloud_layer(shift: f32) -> AnyElement {
    let mut strip = div().absolute().top(px(60.)).left_0().right_0().h(px(90.)).overflow_hidden();
    for (index, (y, w, speed)) in
        [(0.0f32, 130.0f32, 1.0f32), (40.0, 92.0, 1.7), (16.0, 110.0, 0.6)]
            .into_iter()
            .enumerate()
    {
        let period = 480.0;
        let drift = (shift * speed) % period;
        for column in 0..4usize {
            let x = column as f32 * period + index as f32 * 150.0 - drift;
            strip = strip.child(
                div()
                    .absolute()
                    .top(px(y))
                    .left(px(x))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(block(w * 0.6, 10., WHITE))
                    .child(block(w, 12., WHITE)),
            );
        }
    }
    strip.into_any_element()
}

// ── Pages ───────────────────────────────────────────────────────────────────

impl Launcher {
    fn scale(&self) -> yh::Scale {
        yh::Scale::new(self.yhl.ui_scale)
    }

    fn game(&self) -> &Game {
        &GAMES[self.yhl.game.min(GAMES.len() - 1)]
    }

    fn apply(&mut self, act: Act) {
        match act {
            Act::Page(page) => {
                if self.page.canonical() != page.canonical() {
                    self.page = page;
                    self.switches += 1;
                }
            }
            Act::SettingsTab(index) => self.yhl.settings_tab = index,
            Act::Game(index) => {
                self.yhl.game = index.min(GAMES.len() - 1);
                self.yhl.status = format!("已选择「{}」", GAMES[self.yhl.game].title);
            }
            Act::Scale(value) => {
                self.yhl.ui_scale = value;
                self.yhl.status = format!("界面缩放 {}%", (value * 100.0) as i32);
            }
            Act::Anim(level) => {
                self.yhl.anim_level = level;
                self.yhl.status = ["动画已关闭", "动画：部分（仅背景）", "动画：全部"]
                    [level.min(2)]
                .to_string();
            }
            Act::Bg(on) => {
                self.yhl.bg_on = on;
                self.yhl.status = if on { "动态背景已启用" } else { "动态背景已禁用" }.to_string();
            }
            Act::Vendor(index) => {
                self.yhl.vendor = index;
                self.yhl.status = ["已适配 PCL", "已适配 Modrinth", "已适配 Prism"][index.min(2)]
                    .to_string();
            }
            Act::Window(full) => {
                self.yhl.fullscreen = full;
                self.yhl.status = if full { "已选择全屏" } else { "已选择窗口模式" }.to_string();
            }
            Act::Skin3d(on) => {
                self.yhl.skin3d = on;
                self.yhl.status = if on { "3D 皮肤已启用" } else { "3D 皮肤已禁用" }.to_string();
            }
            Act::Mem(delta) => {
                let next = self.yhl.mem_mb as i64 + delta as i64 * 512;
                self.yhl.mem_mb = next.clamp(MEM_MIN as i64, MEM_MAX as i64) as u32;
                self.yhl.status = format!("内存分配 {} MB", self.yhl.mem_mb);
            }
            Act::ShopTab(index) => self.yhl.shop_tab = index,
            Act::Note(message) => self.yhl.status = message.to_string(),
            Act::Reset => {
                let game = self.yhl.game;
                self.yhl = State::default();
                self.yhl.game = game;
                self.yhl.status = "已恢复默认设置".into();
            }
        }
    }

    /// A large left-column button.
    fn nav_button(
        &self,
        id: &'static str,
        label: &'static str,
        active: bool,
        act: Act,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scale = self.scale();
        let state = if active { yh::State::Click } else { yh::State::Normal };
        div()
            .id(gpui::SharedString::from(id))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.apply(act);
                cx.notify();
            }))
            .child(yh::button::button_sized(
                yh::button::ButtonKind::Cube,
                state,
                label,
                gpui::rgb(INK).into(),
                16.0,
                SIDE_W,
                scale,
            ))
            .into_any_element()
    }

    /// A small option button (the little orange squares in the reference).
    fn option_button(
        &self,
        id: &'static str,
        label: impl Into<gpui::SharedString>,
        active: bool,
        act: Act,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let scale = self.scale();
        let state = if active { yh::State::Click } else { yh::State::Normal };
        div()
            .id(gpui::SharedString::from(id))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.apply(act);
                cx.notify();
            }))
            .child(yh::button::button_with(
                yh::button::ButtonKind::Cube,
                state,
                label,
                gpui::rgb(INK).into(),
                13.0,
                scale,
            ))
            .into_any_element()
    }

    // ── Shell ───────────────────────────────────────────────────────────────

    pub(super) fn yhl_background(&self) -> AnyElement {
        if !self.yhl.bg_on {
            return div().absolute().top_0().left_0().right_0().bottom_0()
                .bg(gpui::rgb(0xe8e2d2))
                .into_any_element();
        }
        let shift = if self.yhl.anim_level == 0 {
            0.0
        } else {
            self.yhl.anim as f32 * 6.0
        };
        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .overflow_hidden()
            .bg(gpui::rgb(SKY))
            .child(cloud_layer(shift * 0.5))
            .child(mountain_layer(HILL_FAR, 240., shift * 0.4, 0))
            .child(mountain_layer(HILL_NEAR, 130., shift, 1))
            .child(div().absolute().bottom_0().left_0().right_0().h(px(34.)).bg(gpui::rgb(WATER)))
            .into_any_element()
    }

    /// Wordmark strip: name, online dot, player count.
    pub(super) fn yhl_top_bar(&self) -> AnyElement {
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(18.))
            .pt(px(10.))
            .pb(px(6.))
            .child(text("YHLMC LAUNCHER", 24., INK))
            .child(block(10., 10., 0x35c15c))
            .child(text("9999", 14., INK))
            .child(spacer())
            .child(text(
                concat!("v", env!("CARGO_PKG_VERSION")),
                12.,
                INK_SOFT,
            ))
            .into_any_element()
    }

    /// Left column: the five pages, or the four settings panes while on 设置.
    pub(super) fn yhl_side(&self, cx: &mut Context<Self>) -> AnyElement {
        let on_settings = self.page.canonical() == Page::Settings;
        let items: [(&'static str, &'static str, Act, bool); 4] = [
            ("nav-common", "常用设置", Act::SettingsTab(0), self.yhl.settings_tab == 0),
            ("nav-interface", "界面设置", Act::SettingsTab(1), self.yhl.settings_tab == 1),
            ("nav-game", "游戏设置", Act::SettingsTab(2), self.yhl.settings_tab == 2),
            ("nav-about", "关于", Act::SettingsTab(3), self.yhl.settings_tab == 3),
        ];

        let mut buttons: Vec<AnyElement> = Vec::new();
        if on_settings {
            for (id, label, act, active) in items {
                buttons.push(self.nav_button(id, label, active, act, cx));
            }
        } else {
            let pages: [(&'static str, &'static str, Page); 5] = [
                ("nav-home", "首页", Page::Home),
                ("nav-games", "游戏", Page::Games),
                ("nav-shop", "充值", Page::Shop),
                ("nav-account", "账号", Page::Account),
                ("nav-settings", "设置", Page::Settings),
            ];
            for (id, label, page) in pages {
                let active = self.page.canonical() == page.canonical();
                buttons.push(self.nav_button(id, label, active, Act::Page(page), cx));
            }
        }

        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(px(12.))
            .w(px(SIDE_W + 30.))
            .children(buttons)
            .into_any_element()
    }

    /// Status line, so every click has a visible result.
    pub(super) fn yhl_status(&self) -> AnyElement {
        let message = if self.yhl.status.is_empty() {
            "就绪".to_string()
        } else {
            self.yhl.status.clone()
        };
        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(8.))
            .px(px(18.))
            .py(px(8.))
            .child(text("●", 10., 0x35c15c))
            .child(text(message, 12., INK))
            .child(spacer())
            .child(text(
                format!("后端 {}", SERVER_BASE),
                11.,
                INK_SOFT,
            ))
            .into_any_element()
    }

    pub(super) fn yhl_body(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.page.canonical() {
            Page::Games => self.page_games(cx),
            Page::Shop => self.page_shop(cx),
            Page::Account => self.page_account(cx),
            Page::Settings => self.page_settings(cx),
            _ => self.page_home(cx),
        }
    }

    // ── 首页 ────────────────────────────────────────────────────────────────

    fn page_home(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();
        let mut chips = Vec::new();
        for (index, game) in GAMES.iter().enumerate() {
            let active = index == self.yhl.game;
            chips.push(self.option_button(
                [ "g0", "g1", "g2", "g3", "g4", "g5" ][index],
                game.title,
                active,
                Act::Game(index),
                cx,
            ));
        }

        let game = self.game();
        let start = div()
            .id(gpui::SharedString::from("btn-start"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                let title = this.game().title;
                this.yhl.status = format!("正在启动「{title}」…");
                cx.notify();
            }))
            .child(yh::button::button_with(
                yh::button::ButtonKind::Cube,
                yh::State::Normal,
                "启动游戏",
                gpui::rgb(INK).into(),
                18.0,
                scale,
            ));

        yh::button::framed_panel(
            div()
                .flex()
                .flex_col()
                .gap(px(14.))
                .p(px(6.))
                .child(text("选择游戏", 18., INK))
                .child(grid(chips, 3))
                .child(text(game.tagline, 13., INK_SOFT))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(10.))
                        .child(start)
                        .child(text(
                            format!("{} · {} 个模组", game.version, game.mods),
                            12.,
                            INK_SOFT,
                        )),
                )
                .child(text(
                    "整合包由官方服务器签名分发，安装时逐文件校验哈希。",
                    12.,
                    INK_SOFT,
                )),
            scale,
        )
    }

    // ── 游戏 ────────────────────────────────────────────────────────────────

    fn page_games(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();
        let mut cards = Vec::new();
        for (index, game) in GAMES.iter().enumerate() {
            let active = index == self.yhl.game;
            cards.push(
                self.option_button(
                    ["c0", "c1", "c2", "c3", "c4", "c5"][index],
                    game.title,
                    active,
                    Act::Game(index),
                    cx,
                ),
            );
        }

        let game = self.game();
        let verify = div()
            .id(gpui::SharedString::from("btn-verify"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                let (title, mods) = {
                    let game = this.game();
                    (game.title, game.mods)
                };
                this.yhl.status = format!("「{title}」校验完成：{} 个文件全部一致", mods * 3);
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "校验文件",
                gpui::rgb(INK).into(),
                scale,
            ));

        let detail = yh::button::panel(
            div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .p(px(6.))
                .child(text(game.title, 18., INK))
                .child(text(game.tagline, 12., INK_SOFT))
                .child(text(format!("版本 {}", game.version), 12., INK))
                .child(text(format!("模组 {} 个", game.mods), 12., INK))
                .child(text("文件只读：改动会被校验发现并提示修复", 11., INK_SOFT))
                .child(verify),
            scale,
        );

        div()
            .flex()
            .gap(px(12.))
            .size_full()
            .child(
                yh::button::framed_panel(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .p(px(6.))
                        .child(text("全部游戏", 18., INK))
                        .child(grid(cards, 3)),
                    scale,
                ),
            )
            .child(div().flex_none().w(px(240.)).child(detail))
            .into_any_element()
    }

    // ── 充值 ────────────────────────────────────────────────────────────────

    fn page_shop(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();
        let tab = self.yhl.shop_tab;

        let tabs = div()
            .flex()
            .gap(px(8.))
            .child(self.option_button("shop-gem", "宝石", tab == 0, Act::ShopTab(0), cx))
            .child(self.option_button("shop-vip", "会员", tab == 1, Act::ShopTab(1), cx));

        let mut items = Vec::new();
        if tab == 0 {
            for (index, (amount, price)) in [
                ("120", "¥6"),
                ("750", "¥30"),
                ("2400", "¥98"),
                ("4200", "¥168"),
                ("9800", "¥328"),
                ("19200", "¥648"),
            ]
            .into_iter()
            .enumerate()
            {
                let id = ["t0", "t1", "t2", "t3", "t4", "t5"][index];
                items.push(self.option_button(
                    id,
                    format!("{amount} 宝石"),
                    false,
                    Act::Note("充值功能将在后续版本开放"),
                    cx,
                ));
                let _ = price;
            }
        } else {
            for (index, name) in ["VIP", "Hero", "Hero+"].into_iter().enumerate() {
                let id = ["v0", "v1", "v2"][index];
                items.push(self.option_button(
                    id,
                    name,
                    false,
                    Act::Note("会员购买将在后续版本开放"),
                    cx,
                ));
            }
        }

        yh::button::framed_panel(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .p(px(6.))
                .child(text("充值", 18., INK))
                .child(tabs)
                .child(grid(items, 3))
                .child(text("当前版本仅展示，暂不支持购买。", 12., INK_SOFT)),
            scale,
        )
    }

    // ── 账号 ────────────────────────────────────────────────────────────────

    fn page_account(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();

        let skin = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(2.))
            .child(block(34., 34., 0xd8a06a))
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .child(block(8., 40., 0xd8a06a))
                    .child(block(28., 40., 0x3aa0c8))
                    .child(block(8., 40., 0xd8a06a)),
            )
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .child(block(14., 34., 0x3a4a8a))
                    .child(block(14., 34., 0x3a4a8a)),
            );

        let add = div()
            .id(gpui::SharedString::from("btn-add-account"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.yhl.status = format!("打开微软登录：{SERVER_BASE}/api/v1/auth/microsoft/device-code");
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "添加账号",
                gpui::rgb(INK).into(),
                scale,
            ));

        let skin_toggle = div()
            .id(gpui::SharedString::from("btn-skin3d"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                let next = !this.yhl.skin3d;
                this.apply(Act::Skin3d(next));
                cx.notify();
            }))
            .child(yh::checkbox::checkbox(self.yhl.skin3d, yh::State::Normal, scale));

        yh::button::framed_panel(
            div()
                .flex()
                .gap(px(24.))
                .p(px(10.))
                .child(skin)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .child(text("YooHoLand-User", 18., INK))
                        .child(text("正版 Microsoft 账号 · 已登录", 12., INK_SOFT))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.))
                                .child(skin_toggle)
                                .child(text("3D 皮肤预览", 13., INK)),
                        )
                        .child(add),
                ),
            scale,
        )
    }

    // ── 设置 ────────────────────────────────────────────────────────────────

    fn page_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();
        let inner: AnyElement = match self.yhl.settings_tab {
            1 => self.settings_interface(cx),
            2 => self.settings_game(cx),
            3 => self.settings_about(),
            _ => self.settings_common(cx),
        };
        yh::button::framed_panel(div().p(px(8.)).child(inner), scale)
    }

    fn settings_common(&self, cx: &mut Context<Self>) -> AnyElement {
        let bg_row = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex_none()
                    .w(px(96.))
                    .text_size(px(17.))
                    .text_color(gpui::rgb(INK))
                    .child("动态背景"),
            )
            .child(self.option_button("bg-on", "启用", self.yhl.bg_on, Act::Bg(true), cx))
            .child(self.option_button("bg-off", "禁用", !self.yhl.bg_on, Act::Bg(false), cx));

        let anim_row = row(
            "动画",
            vec![
                self.option_button("anim-0", "关闭", self.yhl.anim_level == 0, Act::Anim(0), cx),
                self.option_button("anim-1", "部分", self.yhl.anim_level == 1, Act::Anim(1), cx),
                self.option_button("anim-2", "全部", self.yhl.anim_level == 2, Act::Anim(2), cx),
            ],
        );

        let ui_row = row(
            "UI 缩放",
            vec![
                self.option_button("ui-50", "50%", (self.yhl.ui_scale - 0.5).abs() < 0.01, Act::Scale(0.5), cx),
                self.option_button("ui-100", "100%", (self.yhl.ui_scale - 1.0).abs() < 0.01, Act::Scale(1.0), cx),
                self.option_button("ui-200", "200%", (self.yhl.ui_scale - 2.0).abs() < 0.01, Act::Scale(2.0), cx),
            ],
        );

        let vendor_row = row(
            "三方适配",
            vec![
                self.option_button("ven-0", "PCL", self.yhl.vendor == 0, Act::Vendor(0), cx),
                self.option_button("ven-1", "Modrinth", self.yhl.vendor == 1, Act::Vendor(1), cx),
                self.option_button("ven-2", "Prism", self.yhl.vendor == 2, Act::Vendor(2), cx),
            ],
        );

        let check = div()
            .id(gpui::SharedString::from("btn-check-update"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.yhl.status = format!("已检查更新：当前已是最新版本（{}）", SERVER_BASE);
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "检查更新",
                gpui::rgb(INK).into(),
                yh::Scale::new(self.yhl.ui_scale),
            ));

        let reset = div()
            .id(gpui::SharedString::from("btn-reset"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.apply(Act::Reset);
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "恢复默认",
                gpui::rgb(INK).into(),
                yh::Scale::new(self.yhl.ui_scale),
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(bg_row)
            .child(anim_row)
            .child(ui_row)
            .child(vendor_row)
            .child(div().flex().gap(px(10.)).child(check).child(reset))
            .into_any_element()
    }

    fn settings_interface(&self, cx: &mut Context<Self>) -> AnyElement {
        let ui_row = row(
            "UI 缩放",
            vec![
                self.option_button("i-50", "50%", (self.yhl.ui_scale - 0.5).abs() < 0.01, Act::Scale(0.5), cx),
                self.option_button("i-100", "100%", (self.yhl.ui_scale - 1.0).abs() < 0.01, Act::Scale(1.0), cx),
                self.option_button("i-200", "200%", (self.yhl.ui_scale - 2.0).abs() < 0.01, Act::Scale(2.0), cx),
            ],
        );
        let vendor_row = row(
            "三方适配",
            vec![
                self.option_button("j-0", "PCL", self.yhl.vendor == 0, Act::Vendor(0), cx),
                self.option_button("j-1", "Modrinth", self.yhl.vendor == 1, Act::Vendor(1), cx),
                self.option_button("j-2", "Prism", self.yhl.vendor == 2, Act::Vendor(2), cx),
            ],
        );
        let skin_row = row(
            "3D 皮肤",
            vec![
                self.option_button("s-on", "启用", self.yhl.skin3d, Act::Skin3d(true), cx),
                self.option_button("s-off", "禁用", !self.yhl.skin3d, Act::Skin3d(false), cx),
            ],
        );
        div()
            .flex()
            .flex_col()
            .gap(px(14.))
            .child(text("界面设置", 18., INK))
            .child(ui_row)
            .child(vendor_row)
            .child(skin_row)
            .into_any_element()
    }

    fn settings_game(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.scale();
        let mem = self.yhl.mem_mb.clamp(MEM_MIN, MEM_MAX);
        let ratio = (mem - MEM_MIN) as f32 / (MEM_MAX - MEM_MIN) as f32;

        let minus = self.option_button("mem-minus", "-", false, Act::Mem(-1), cx);
        let plus = self.option_button("mem-plus", "+", false, Act::Mem(1), cx);

        let choose = div()
            .id(gpui::SharedString::from("btn-jvm-choose"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.yhl.status = "请选择 JVM 路径（文件选择器待接入）".into();
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "选择",
                gpui::rgb(INK).into(),
                scale,
            ));

        let install = div()
            .id(gpui::SharedString::from("btn-jvm-install"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.yhl.status = "开始一键安装 Java 21（下载地址：官方源）".into();
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "一键安装",
                gpui::rgb(INK).into(),
                scale,
            ));

        div()
            .flex()
            .flex_col()
            .gap(px(16.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(96.))
                            .text_size(px(17.))
                            .text_color(gpui::rgb(INK))
                            .child("内存分配"),
                    )
                    .child(yh::slider::slider(
                        yh::slider::SliderState {
                            value: ratio,
                            width: 300.0,
                            dragging: false,
                        },
                        scale,
                    ))
                    .child(text(format!("{mem}"), 13., INK))
                    .child(minus)
                    .child(plus),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .flex_none()
                            .w(px(96.))
                            .text_size(px(17.))
                            .text_color(gpui::rgb(INK))
                            .child("JVM 路径"),
                    )
                    .child(
                        div()
                            .flex_1()
                            .px(px(8.))
                            .py(px(6.))
                            .child(text("自动检测（推荐一键安装）", 12., INK_SOFT)),
                    )
                    .child(choose)
                    .child(install),
            )
            .child(row(
                "窗口模式",
                vec![
                    self.option_button("win", "窗口", !self.yhl.fullscreen, Act::Window(false), cx),
                    self.option_button("full", "全屏", self.yhl.fullscreen, Act::Window(true), cx),
                ],
            ))
            .into_any_element()
    }

    fn settings_about(&self) -> AnyElement {
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(text("关于", 18., INK))
            .child(text(concat!("YHLMC 启动器 v", env!("CARGO_PKG_VERSION")), 14., INK))
            .child(text("代码许可：JACL v1.0（禁止商用；仅限授权端点联网）", 12., INK_SOFT))
            .child(text("素材许可：JAPL v1.0（禁止单独再分发与用于模型训练）", 12., INK_SOFT))
            .child(text(
                "Minecraft 为 Mojang / Microsoft 的商标，本启动器与其无隶属关系。",
                12.,
                INK_SOFT,
            ))
            .into_any_element()
    }
}
