//! The YHLMC launcher's own UI: five top-bar pages (首页 / 游戏 / 充值 / 账号 / 设置),
//! the top and bottom bars, and the layered parallax background.
//!
//! Everything is drawn with `yhll_ui` 9-slice pieces (pixel-art panels and buttons)
//! plus plain `div`s. There are no bitmap backgrounds: the sky and the two mountain
//! ranges are stacked rectangles, so the parallax layers cost nothing and ship
//! without art assets. Layers advance at 2 fps (see the ticker in `Launcher::new`).

use gpui::{div, prelude::*, px, AnyElement, ClickEvent, Context, IntoElement};
use yhll_ui as yh;

use super::{Launcher, Page};

// ── Palette ─────────────────────────────────────────────────────────────────

pub const ORANGE: u32 = 0xffb330;
pub const ORANGE_DEEP: u32 = 0xe08e14;
pub const INK: u32 = 0x33220f;
pub const PAPER: u32 = 0xfffaf0;
pub const PAPER_DIM: u32 = 0xf2e6cf;
pub const BROWN: u32 = 0x6b4a1f;
pub const MUTED: u32 = 0x8a7458;
pub const GEM: u32 = 0x35c1d6;
pub const VIP: u32 = 0xff6f61;

// ── Demo catalogue ──────────────────────────────────────────────────────────
// Replaced by the signed manifest from `yhl_server` once the client talks to it;
// the shape (name, version, palette) stays the same.

pub struct Game {
    pub title: &'static str,
    pub tagline: &'static str,
    pub version: &'static str,
    pub sky: u32,
    pub far: u32,
    pub near: u32,
}

pub const GAMES: [Game; 6] = [
    Game {
        title: "悠活大陆",
        tagline: "生存 · 建筑 · 红石",
        version: "1.21.1",
        sky: 0x8fd3ff,
        far: 0x6f9fd8,
        near: 0x4f7a4a,
    },
    Game {
        title: "空岛生存",
        tagline: "从一棵树开始",
        version: "1.20.4",
        sky: 0xffd8a8,
        far: 0xe0a05e,
        near: 0x8a5c2c,
    },
    Game {
        title: "勇者冒险",
        tagline: "地牢 · 副本 · Boss",
        version: "1.21.1",
        sky: 0xbfa7f0,
        far: 0x8a6fd0,
        near: 0x4a3a7a,
    },
    Game {
        title: "科技工厂",
        tagline: "自动化 · 能源 · 物流",
        version: "1.20.1",
        sky: 0xa8e0d8,
        far: 0x5fa89e,
        near: 0x2e5f58,
    },
    Game {
        title: "魔法学院",
        tagline: "法术 · 咒语 · 附魔",
        version: "1.21.1",
        sky: 0xffc0d8,
        far: 0xd07aa0,
        near: 0x7a3f5c,
    },
    Game {
        title: "休闲养老",
        tagline: "钓鱼 · 种田 · 看风景",
        version: "1.20.4",
        sky: 0xd8f0a0,
        far: 0x8fb85e,
        near: 0x4f6f30,
    },
];

// ── UI state owned by the launcher ──────────────────────────────────────────

pub struct State {
    /// Index into [`GAMES`]; shared by the Home carousel and the Games page.
    pub game: usize,
    /// 0 = 宝石, 1 = 会员.
    pub shop_tab: usize,
    /// 0 = 常用设置, 1 = 界面设置, 2 = 游戏设置, 3 = 关于.
    pub settings_tab: usize,
    /// Allocated heap for the game, in MB.
    pub mem_mb: u32,
    /// 0.5, 1.0 or 2.0.
    pub ui_scale: f32,
    pub fullscreen: bool,
    pub auto_java: bool,
    pub skip_opening: bool,
    pub parallax: bool,
    /// Advanced by the 2 fps ticker; drives the parallax offset.
    pub anim: u64,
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
            auto_java: true,
            skip_opening: true,
            parallax: true,
            anim: 0,
        }
    }
}

const MEM_MIN: u32 = 1024;
const MEM_MAX: u32 = 8192;

// ── Small building blocks ───────────────────────────────────────────────────

fn text(value: impl Into<gpui::SharedString>, size: f32, color: u32) -> impl IntoElement {
    let value: gpui::SharedString = value.into();
    div()
        .text_size(px(size))
        .text_color(gpui::rgb(color))
        .child(value)
}

fn block(width: f32, height: f32, color: u32) -> impl IntoElement {
    div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .bg(gpui::rgb(color))
}

fn spacer() -> impl IntoElement {
    div().flex_1()
}

/// A paper card with a brown outline — the base for every content box.
fn card(children: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .p(px(12.))
        .bg(gpui::rgb(PAPER))
        .border_1()
        .border_color(gpui::rgb(BROWN))
        .child(children)
}

/// A horizontal label/value row used across the settings panes.
fn check_row(on: bool) -> AnyElement {
    let marker = if on { ORANGE } else { PAPER_DIM };
    div()
        .flex()
        .flex_none()
        .items_center()
        .w(px(22.))
        .h(px(22.))
        .justify_center()
        .bg(gpui::rgb(marker))
        .border_1()
        .border_color(gpui::rgb(BROWN))
        .child(text(if on { "✔" } else { "" }, 14., INK))
        .into_any_element()
}

// ── Background: sky + two parallax mountain ranges ─────────────────────────

fn mountain_layer(color: u32, height: f32, shift: f32, seed: usize) -> AnyElement {
    const STEP: f32 = 130.0;
    let mut strip = div()
        .absolute()
        .bottom_0()
        .left_0()
        .right_0()
        .h(px(height))
        .overflow_hidden();

    // One extra column on each side so the wrap-around never shows a gap.
    for column in 0..10usize {
        let x = column as f32 * STEP - STEP - shift;
        // Slightly different silhouettes keep the two ranges from lining up.
        let (peak, mid, base) = match (column + seed) % 3 {
            0 => (0.35, 0.32, 0.33),
            1 => (0.28, 0.38, 0.34),
            _ => (0.42, 0.30, 0.28),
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
    let mut strip = div().absolute().top(px(70.)).left_0().right_0().h(px(40.));
    for (index, (y, w, speed)) in [(0.0f32, 110.0f32, 1.0f32), (22.0, 76.0, 1.6), (8.0, 92.0, 0.6)]
        .into_iter()
        .enumerate()
    {
        let period = 420.0;
        let drift = (shift * speed) % period;
        for column in 0..4usize {
            let x = column as f32 * period + index as f32 * 140.0 - drift;
            strip = strip.child(
                div()
                    .absolute()
                    .top(px(y))
                    .left(px(x))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(block(w * 0.55, 10., 0xffffff))
                    .child(block(w, 12., 0xffffff)),
            );
        }
    }
    strip.into_any_element()
}

// ── Pages ───────────────────────────────────────────────────────────────────

impl Launcher {
    /// Scale chosen on the 界面设置 page.
    fn yhl_scale(&self) -> yh::Scale {
        yh::Scale::new(self.yhl.ui_scale)
    }

    fn yhl_game(&self) -> &Game {
        &GAMES[self.yhl.game.min(GAMES.len() - 1)]
    }

    /// Layered parallax backdrop for the current game.
    pub(super) fn yhl_background(&self) -> AnyElement {
        let game = self.yhl_game();
        let shift = if self.yhl.parallax {
            self.yhl.anim as f32 * 6.0
        } else {
            0.0
        };

        div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .bottom_0()
            .overflow_hidden()
            .bg(gpui::rgb(game.sky))
            .child(cloud_layer(shift * 0.5))
            .child(mountain_layer(game.far, 190., shift * 0.4, 0))
            .child(mountain_layer(game.near, 120., shift, 1))
            .into_any_element()
    }

    /// Wordmark, the five tabs, and the settings shortcut.
    pub(super) fn yhl_top_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();

        let mut tabs: Vec<AnyElement> = Vec::new();
        for (page, label, _) in Page::TOP_BAR.iter() {
            let page = *page;
            let active = self.page.canonical() == page.canonical();
            let color = if active { 0xffffff } else { INK };
            tabs.push(
                div()
                    .id(gpui::SharedString::from("yhl-c0"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if this.page.canonical() != page.canonical() {
                            this.page = page;
                            this.switches += 1;
                            cx.notify();
                        }
                    }))
                    .child(yh::button::button(
                        yh::button::ButtonKind::Cube,
                        *label,
                        gpui::rgb(color).into(),
                        scale,
                    ))
                    .into_any_element(),
            );
        }

        div()
            .flex_none()
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .bg(gpui::rgb(PAPER))
            .border_1()
            .border_color(gpui::rgb(BROWN))
            // Wordmark: a green "online" dot, the name, and the version.
            .child(block(10., 10., 0x39c15c))
            .child(text("YHLMC", 20., INK))
            .child(text(concat!("v", env!("CARGO_PKG_VERSION")), 11., MUTED))
            .child(div().flex_1())
            .children(tabs)
            .into_any_element()
    }

    /// Account strip and the big start button.
    pub(super) fn yhl_bottom_bar(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        let game = self.yhl_game();
        let launch = div()
            .id(gpui::SharedString::from("yhl-c1"))
            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                this.page = Page::Home;
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Cube,
                "启动游戏",
                gpui::rgb(0xffffff).into(),
                scale,
            ));

        div()
            .flex_none()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(10.))
            .px(px(16.))
            .py(px(10.))
            .bg(gpui::rgb(PAPER))
            .border_1()
            .border_color(gpui::rgb(BROWN))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(block(24., 24., 0x4f7a4a))
                    .child(text("YooHoLand-User", 13., INK))
                    .child(text("·", 13., MUTED))
                    .child(text(game.title, 13., MUTED)),
            )
            .child(text(format!("内存 {} MB", self.yhl.mem_mb), 12., MUTED))
            .child(launch)
            .into_any_element()
    }

    /// Whatever page is selected.
    pub(super) fn yhl_body(&self, cx: &mut Context<Self>) -> AnyElement {
        match self.page.canonical() {
            Page::Games => self.yhl_games(cx),
            Page::Shop => self.yhl_shop(cx),
            Page::Account => self.yhl_account(cx),
            Page::Settings => self.yhl_settings(cx),
            _ => self.yhl_home(cx),
        }
    }

    // ── 首页：游戏轮播 + 公告 + 启动 ────────────────────────────────────────

    fn yhl_home(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        let game_index_now = self.yhl.game;

        // Game carousel: each chip selects the game shown on every page.
        let mut chips: Vec<AnyElement> = Vec::new();
        for (index, game) in GAMES.iter().enumerate() {
            let selected = index == game_index_now;
            let background = if selected { ORANGE } else { PAPER };
            chips.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(4.))
                    .px(px(12.))
                    .py(px(8.))
                    .bg(gpui::rgb(background))
                    .border_1()
                    .border_color(gpui::rgb(BROWN))
                    .id(gpui::SharedString::from("yhl-c2"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.yhl.game = index;
                        cx.notify();
                    }))
                    .child(text(game.title, 14., INK))
                    .child(text(game.version, 10., MUTED))
                    .into_any_element(),
            );
        }

        let game = self.yhl_game();

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(div().flex().items_center().gap(px(8.)).children(chips))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .gap(px(12.))
                    // Announcement card.
                    .child(
                        div()
                            .flex_1()
                            .child(card(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(10.))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(text("公告", 18., INK))
                                            .child(block(60., 3., ORANGE)),
                                    )
                                    .child(text(
                                        "YHLMC 启动器 v0.3 已上线：全新像素界面、游戏选择与分图层视差背景。",
                                        13.,
                                        INK,
                                    ))
                                    .child(text(
                                        "整合包由官方服务器签名分发，客户端会校验每个文件的哈希；\
                                         游戏文件被改动时会提示修复。",
                                        12.,
                                        MUTED,
                                    ))
                                    .child(text("更新检查与账号登录已接入，充值功能将在后续版本开放。", 12., MUTED)),
                            ))
                            .into_any_element(),
                    )
                    // Current game card.
                    .child(
                        div()
                            .flex_none()
                            .w(px(300.))
                            .child(card(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.))
                                    .child(block(280., 96., game.far))
                                    .child(text(game.title, 20., INK))
                                    .child(text(game.tagline, 12., MUTED))
                                    .child(text(format!("Minecraft {}", game.version), 12., MUTED))
                                    .child(
                                        div()
                                            .id(gpui::SharedString::from("yhl-c3"))
                                            .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                                                this.page = Page::Games;
                                                cx.notify();
                                            }))
                                            .child(yh::button::button(
                                                yh::button::ButtonKind::Cube,
                                                "查看详情",
                                                gpui::rgb(0xffffff).into(),
                                                scale,
                                            )),
                                    ),
                            ))
                            .into_any_element(),
                    ),
            )
            .into_any_element()
    }

    // ── 游戏：卡片网格 + 右侧详情 ─────────────────────────────────────────

    fn yhl_games(&self, cx: &mut Context<Self>) -> AnyElement {
        let selected = self.yhl.game;
        let mut rows: Vec<AnyElement> = Vec::new();

        for row in 0..2usize {
            let mut cards: Vec<AnyElement> = Vec::new();
            for column in 0..3usize {
                let index = row * 3 + column;
                let Some(game) = GAMES.get(index) else {
                    continue;
                };
                let active = index == selected;
                cards.push(
                    div()
                        .flex_1()
                        .p(px(8.))
                        .bg(gpui::rgb(if active { ORANGE } else { PAPER }))
                        .border_1()
                        .border_color(gpui::rgb(BROWN))
                        .id(gpui::SharedString::from("yhl-c4"))
                        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                            this.yhl.game = index;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .child(block(150., 70., game.far))
                                .child(text(game.title, 14., INK))
                                .child(text(game.tagline, 10., MUTED)),
                        )
                        .into_any_element(),
                );
            }
            rows.push(div().flex().gap(px(10.)).children(cards).into_any_element());
        }

        let game = self.yhl_game();

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .p(px(16.))
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(px(10.))
                    .child(text("全部游戏", 18., 0xffffff))
                    .children(rows),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(320.))
                    .child(card(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(8.))
                            .child(block(296., 120., game.near))
                            .child(text(game.title, 20., INK))
                            .child(text(game.tagline, 12., MUTED))
                            .child(text(format!("版本 {}", game.version), 12., INK))
                            .child(text("文件校验：SHA-256 逐文件比对", 11., MUTED))
                            .child(text("更新来源：官方签名清单", 11., MUTED))
                            .child(text("游戏文件为只读：启动器会拒绝被改动过的文件并提示修复。", 11., MUTED)),
                    ))
                    .into_any_element(),
            )
            .into_any_element()
    }

    // ── 充值：宝石 / 会员 ─────────────────────────────────────────────────

    fn yhl_shop(&self, cx: &mut Context<Self>) -> AnyElement {
        let tab = self.yhl.shop_tab;
        let tabs = div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(self.shop_tab_button(0, "宝石", cx))
            .child(self.shop_tab_button(1, "会员", cx))
            .child(spacer())
            .child(text("充值功能将在后续版本开放，当前仅作展示。", 11., 0xffffff));

        let mut items: Vec<AnyElement> = Vec::new();
        if tab == 0 {
            for (amount, price) in [
                ("120", "¥6"),
                ("750", "¥30"),
                ("2400", "¥98"),
                ("4200", "¥168"),
                ("9800", "¥328"),
                ("19200", "¥648"),
            ] {
                items.push(
                    div()
                        .flex_1()
                        .p(px(12.))
                        .bg(gpui::rgb(PAPER))
                        .border_1()
                        .border_color(gpui::rgb(BROWN))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.))
                                .child(block(28., 28., GEM))
                                .child(text(format!("{amount} 宝石"), 15., INK))
                                .child(text(price, 13., ORANGE_DEEP)),
                        )
                        .into_any_element(),
                );
            }
        } else {
            for (name, price, color) in [
                ("VIP", "¥18 / 月", 0xffcf5c),
                ("Hero", "¥30 / 月", 0xff9f43),
                ("Hero+", "¥68 / 月", VIP),
            ] {
                items.push(
                    div()
                        .flex_1()
                        .p(px(12.))
                        .bg(gpui::rgb(PAPER))
                        .border_1()
                        .border_color(gpui::rgb(BROWN))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .gap(px(6.))
                                .child(block(28., 28., color))
                                .child(text(name, 16., INK))
                                .child(text(price, 13., ORANGE_DEEP))
                                .child(text("专属称号 · 进服优先", 10., MUTED)),
                        )
                        .into_any_element(),
                );
            }
        }

        let mut grid_rows: Vec<AnyElement> = Vec::new();
        let mut row: Vec<AnyElement> = Vec::new();
        for (index, item) in items.into_iter().enumerate() {
            row.push(item);
            if index % 3 == 2 {
                grid_rows.push(div().flex().gap(px(10.)).children(std::mem::take(&mut row)).into_any_element());
            }
        }
        if !row.is_empty() {
            grid_rows.push(div().flex().gap(px(10.)).children(row).into_any_element());
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(12.))
            .p(px(16.))
            .child(tabs)
            .child(div().flex().flex_col().gap(px(10.)).children(grid_rows))
            .into_any_element()
    }

    /// One tab of the 充值 page (宝石 / 会员).
    fn shop_tab_button(&self, index: usize, label: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let active = self.yhl.shop_tab == index;
        div()
            .flex_none()
            .px(px(14.))
            .py(px(6.))
            .bg(gpui::rgb(if active { ORANGE } else { PAPER }))
            .border_1()
            .border_color(gpui::rgb(BROWN))
            .id(gpui::SharedString::from("yhl-c5"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.yhl.shop_tab = index;
                cx.notify();
            }))
            .child(text(label, 14., INK))
            .into_any_element()
    }

    // ── 账号：皮肤预览 + 账号列表 ────────────────────────────────────────

    fn yhl_account(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        // A blocky Steve, drawn from rectangles: no texture assets needed.
        let skin = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(px(2.))
            .child(block(34., 34., 0xd8a06a)) // head
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .child(block(8., 40., 0xd8a06a)) // left arm
                    .child(block(28., 40., 0x3aa0c8)) // torso
                    .child(block(8., 40., 0xd8a06a)), // right arm
            )
            .child(
                div()
                    .flex()
                    .gap(px(2.))
                    .child(block(14., 34., 0x3a4a8a))
                    .child(block(14., 34., 0x3a4a8a)),
            );

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .p(px(16.))
            .child(
                div()
                    .flex_1()
                    .child(card(
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(10.))
                            .child(skin)
                            .child(text("YooHoLand-User", 16., INK))
                            .child(text("正版 Microsoft 账号 · 已登录", 11., MUTED)),
                    ))
                    .into_any_element(),
            )
            .child(
                div()
                    .flex_none()
                    .w(px(320.))
                    .child(card(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(10.))
                            .child(text("账号", 16., INK))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.))
                                    .child(block(20., 20., 0x4f7a4a))
                                    .child(text("YooHoLand-User", 13., INK)),
                            )
                            .child(text("每个账号独立保存登录凭据，切换账号不会丢失设置。", 11., MUTED))
                            .child(
                                div()
                                    .id(gpui::SharedString::from("yhl-c6"))
                                    .on_click(cx.listener(|_: &mut Launcher, _: &ClickEvent, _, _| {}))
                                    .child(yh::button::button(
                                        yh::button::ButtonKind::Cube,
                                        "添加账号",
                                        gpui::rgb(0xffffff).into(),
                                        scale,
                                    )),
                            ),
                    ))
                    .into_any_element(),
            )
            .into_any_element()
    }

    // ── 设置：左侧导航 + 右侧面板 ────────────────────────────────────────

    fn yhl_settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        let tab = self.yhl.settings_tab;

        let mut nav: Vec<AnyElement> = Vec::new();
        for (index, label) in ["常用设置", "界面设置", "游戏设置", "关于"].into_iter().enumerate() {
            let active = index == tab;
            nav.push(
                div()
                    .w(px(140.))
                    .px(px(10.))
                    .py(px(7.))
                    .bg(gpui::rgb(if active { ORANGE } else { PAPER }))
                    .border_1()
                    .border_color(gpui::rgb(BROWN))
                    .id(gpui::SharedString::from("yhl-c7"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.yhl.settings_tab = index;
                        cx.notify();
                    }))
                    .child(text(label, 13., INK))
                    .into_any_element(),
            );
        }

        let pane: AnyElement = match tab {
            1 => self.yhl_settings_interface(cx),
            2 => self.yhl_settings_game(cx),
            3 => self.yhl_settings_about(),
            _ => self.yhl_settings_common(cx),
        };

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .p(px(16.))
            .child(div().flex_none().flex().flex_col().gap(px(6.)).children(nav))
            .child(div().flex_1().child(pane))
            .into_any_element()
    }

    fn yhl_settings_common(&self, cx: &mut Context<Self>) -> AnyElement {
        let rows = [
            ("跳过启动动画", self.yhl.skip_opening, 0usize),
            ("背景视差动画", self.yhl.parallax, 1usize),
            ("自动安装 Java", self.yhl.auto_java, 2usize),
        ];
        let mut items: Vec<AnyElement> = Vec::new();
        for (label, on, which) in rows {
            items.push(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .id(gpui::SharedString::from("yhl-c8"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        match which {
                            0 => this.yhl.skip_opening = !this.yhl.skip_opening,
                            1 => this.yhl.parallax = !this.yhl.parallax,
                            _ => this.yhl.auto_java = !this.yhl.auto_java,
                        }
                        cx.notify();
                    }))
                    .child(check_row(on))
                    .child(text(label, 13., INK))
                    .into_any_element(),
            );
        }

        card(div().flex().flex_col().gap(px(12.)).child(text("常用设置", 16., INK)).children(items))
            .into_any_element()
    }

    fn yhl_settings_interface(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        let current = self.yhl.ui_scale;
        let mut scales: Vec<AnyElement> = Vec::new();
        for (value, label) in [(0.5f32, "50%"), (1.0, "100%"), (2.0, "200%")] {
            let active = (current - value).abs() < 0.01;
            scales.push(
                div()
                    .px(px(10.))
                    .py(px(5.))
                    .bg(gpui::rgb(if active { ORANGE } else { PAPER_DIM }))
                    .border_1()
                    .border_color(gpui::rgb(BROWN))
                    .id(gpui::SharedString::from("yhl-c9"))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.yhl.ui_scale = value;
                        cx.notify();
                    }))
                    .child(text(label, 13., INK))
                    .into_any_element(),
            );
        }

        card(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(text("界面设置", 16., INK))
                .child(text("界面缩放", 12., MUTED))
                .child(div().flex().gap(px(8.)).children(scales))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .id(gpui::SharedString::from("yhl-c10"))
                        .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                            this.yhl.parallax = !this.yhl.parallax;
                            cx.notify();
                        }))
                        .child(check_row(self.yhl.parallax))
                        .child(text("分图层视差背景（2 fps）", 13., INK)),
                )
                .child(
                    div()
                        .flex()
                        .gap(px(8.))
                        .child(yh::button::button(
                            yh::button::ButtonKind::Blank,
                            "预览 100%",
                            gpui::rgb(INK).into(),
                            scale,
                        )),
                ),
        )
        .into_any_element()
    }

    /// One step of the memory stepper on 游戏设置 (-512 MB / +512 MB).
    fn mem_step_button(&self, delta: i32, label: &'static str, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        div()
            .id(gpui::SharedString::from("yhl-c11"))
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                let step = delta as i64 * 512;
                let next = this.yhl.mem_mb as i64 + step;
                this.yhl.mem_mb = next.clamp(MEM_MIN as i64, MEM_MAX as i64) as u32;
                cx.notify();
            }))
            .child(yh::button::button(
                yh::button::ButtonKind::Blank,
                label,
                gpui::rgb(INK).into(),
                scale,
            ))
            .into_any_element()
    }

    fn yhl_settings_game(&self, cx: &mut Context<Self>) -> AnyElement {
        let scale = self.yhl_scale();
        let mem = self.yhl.mem_mb.clamp(MEM_MIN, MEM_MAX);
        let ratio = (mem - MEM_MIN) as f32 / (MEM_MAX - MEM_MIN) as f32;

        card(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(text("游戏设置", 16., INK))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(text(format!("内存分配 {mem} MB"), 13., INK))
                        .child(spacer())
                        .child(self.mem_step_button(-1, "-", cx))
                        .child(self.mem_step_button(1, "+", cx)),
                )
                .child(yh::slider::slider(
                    yh::slider::SliderState {
                        value: ratio,
                        width: 420.0,
                        dragging: false,
                    },
                    scale,
                ))
                .child(text("JVM 路径", 12., MUTED))
                .child(
                    div()
                        .px(px(8.))
                        .py(px(6.))
                        .bg(gpui::rgb(PAPER_DIM))
                        .border_1()
                        .border_color(gpui::rgb(BROWN))
                        .child(text("自动检测（一键安装）", 12., INK)),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .id(gpui::SharedString::from("yhl-c12"))
                        .on_click(cx.listener(|this: &mut Launcher, _: &ClickEvent, _, cx| {
                            this.yhl.fullscreen = !this.yhl.fullscreen;
                            cx.notify();
                        }))
                        .child(check_row(self.yhl.fullscreen))
                        .child(text("全屏启动（关闭则为窗口模式）", 13., INK)),
                ),
        )
        .into_any_element()
    }

    fn yhl_settings_about(&self) -> AnyElement {
        card(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(text("关于", 16., INK))
                .child(text(
                    concat!("YHLMC 启动器 v", env!("CARGO_PKG_VERSION")),
                    13.,
                    INK,
                ))
                .child(text("代码许可：JACL v1.0（禁止商用；仅限授权端点联网）", 11., MUTED))
                .child(text("素材许可：JAPL v1.0（禁止单独再分发与用于模型训练）", 11., MUTED))
                .child(text("Minecraft 为 Mojang / Microsoft 的商标，本启动器与其无隶属关系。", 11., MUTED)),
        )
        .into_any_element()
    }
}
