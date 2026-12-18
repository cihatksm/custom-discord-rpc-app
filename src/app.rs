use crate::config::{
    AppConfig, ButtonConfig, ConfigStorage, MAX_BUTTONS, MAX_BUTTON_LABEL_CHARS,
};
use crate::rpc::{RpcHandle, RpcStatus};
use crate::update::{UpdateChecker, UpdateStatus, CURRENT_VERSION};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, RichText, ScrollArea, Stroke, TextEdit,
    Vec2,
};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const BG: Color32 = Color32::from_rgb(0x20, 0x22, 0x25);
const PANEL: Color32 = Color32::from_rgb(0x2f, 0x31, 0x36);
const INPUT: Color32 = Color32::from_rgb(0x40, 0x44, 0x4b);
const BORDER: Color32 = Color32::from_rgb(0x40, 0x44, 0x4b);
const TEXT: Color32 = Color32::from_rgb(0xff, 0xff, 0xff);
const MUTED: Color32 = Color32::from_rgb(0xb9, 0xbb, 0xbe);
const DIM: Color32 = Color32::from_rgb(0x72, 0x76, 0x7d);
const ACCENT: Color32 = Color32::from_rgb(0x58, 0x65, 0xf2);
const GREEN: Color32 = Color32::from_rgb(0x57, 0xf2, 0x87);
const RED: Color32 = Color32::from_rgb(0xed, 0x42, 0x45);
const GREEN_BG: Color32 = Color32::from_rgb(0x1a, 0x3a, 0x2a);
const RED_SOFT: Color32 = Color32::from_rgb(0xf3, 0x86, 0x88);
const YELLOW: Color32 = Color32::from_rgb(0xfe, 0xe7, 0x5c);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Settings,
}

#[derive(Clone)]
enum Dialog {
    Message { title: String, body: String },
    ConfirmReset,
}

pub struct RpcApp {
    /// Saved settings used for connections.
    config: AppConfig,
    /// Draft settings edited in the Settings tab.
    draft: AppConfig,
    rpc: RpcHandle,
    updates: UpdateChecker,
    logo: Option<egui::TextureHandle>,
    tab: Tab,
    dialog: Option<Dialog>,
}

impl RpcApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_style(&cc.egui_ctx);
        let config = ConfigStorage::load();
        let draft = config.clone();
        Self {
            config,
            draft,
            rpc: RpcHandle::spawn(),
            updates: UpdateChecker::new(),
            logo: load_logo_texture(&cc.egui_ctx),
            tab: Tab::Home,
            dialog: None,
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if let Some(logo) = &self.logo {
                ui.add(
                    egui::Image::new((logo.id(), Vec2::splat(28.0))).corner_radius(7.0),
                );
            }
            ui.label(RichText::new("Discord RPC").size(20.0).strong().color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .selectable_label(self.tab == Tab::Settings, RichText::new("Settings").strong())
                    .clicked()
                {
                    self.tab = Tab::Settings;
                }
                if ui
                    .selectable_label(self.tab == Tab::Home, RichText::new("Home").strong())
                    .clicked()
                {
                    self.tab = Tab::Home;
                }
            });
        });
        ui.add_space(2.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, BORDER);
        ui.add_space(4.0);
    }

    fn home_tab(&mut self, ui: &mut egui::Ui, status: &RpcStatus) {
        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if let Some(logo) = &self.logo {
                        ui.add(
                            egui::Image::new((logo.id(), Vec2::splat(76.0))).corner_radius(18.0),
                        );
                        ui.add_space(6.0);
                    }
                    ui.label(
                        RichText::new("Discord RPC Manager")
                            .size(24.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.label(
                        RichText::new("Easily manage your Discord Rich Presence")
                            .size(13.0)
                            .color(MUTED),
                    );
                });
                ui.add_space(14.0);

                self.status_card(ui, status);
                self.update_card(ui);
                self.activity_preview(ui);
                self.info_box(ui);
                ui.add_space(20.0);
            });
    }

    fn update_card(&mut self, ui: &mut egui::Ui) {
        let update_status = self.updates.status();
        let checking = update_status == UpdateStatus::Checking;

        Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(16.0)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Application Updates")
                            .size(16.0)
                            .strong()
                            .color(TEXT),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("Current: v{CURRENT_VERSION}"))
                                .size(11.0)
                                .color(DIM),
                        );
                    });
                });
                ui.add_space(4.0);

                match &update_status {
                    UpdateStatus::Idle => {
                        ui.label(
                            RichText::new("Check GitHub Releases for the latest version.")
                                .size(13.0)
                                .color(MUTED),
                        );
                    }
                    UpdateStatus::Checking => {
                        ui.label(
                            RichText::new("Checking GitHub Releases...")
                                .size(13.0)
                                .color(MUTED),
                        );
                    }
                    UpdateStatus::UpToDate { latest } => {
                        ui.label(
                            RichText::new(format!(
                                "You are up to date (latest release: {latest})."
                            ))
                            .size(13.0)
                            .color(GREEN),
                        );
                    }
                    UpdateStatus::Available { latest, url } => {
                        ui.label(
                            RichText::new(format!(
                                "Update available: {latest} (current: v{CURRENT_VERSION})."
                            ))
                            .size(13.0)
                            .strong()
                            .color(YELLOW),
                        );
                        ui.add_space(6.0);
                        let open_button = egui::Button::new(
                            RichText::new("Open Releases Page")
                                .strong()
                                .color(Color32::WHITE),
                        )
                        .fill(ACCENT)
                        .min_size(Vec2::new(ui.available_width(), 38.0))
                        .corner_radius(10.0);
                        if ui.add(open_button).clicked() {
                            let _ = webbrowser::open(url);
                        }
                    }
                    UpdateStatus::Error(error) => {
                        ui.label(RichText::new(error).size(13.0).color(RED_SOFT));
                    }
                }

                ui.add_space(10.0);
                let button_text = if checking {
                    "Checking..."
                } else {
                    "Check for Updates"
                };
                let check_button = egui::Button::new(
                    RichText::new(button_text)
                        .size(14.0)
                        .strong()
                        .color(TEXT),
                )
                .fill(INPUT)
                .stroke(Stroke::new(1.0, ACCENT))
                .min_size(Vec2::new(ui.available_width(), 38.0))
                .corner_radius(10.0);
                if ui.add_enabled(!checking, check_button).clicked() {
                    self.updates.check();
                }
            });
        ui.add_space(14.0);
    }

    fn status_card(&mut self, ui: &mut egui::Ui, status: &RpcStatus) {
        let connected = status.connected;
        let card_bg = if connected { GREEN_BG } else { PANEL };
        let border = if connected { GREEN } else { BORDER };

        Frame::new()
            .fill(card_bg)
            .stroke(Stroke::new(1.0, border))
            .corner_radius(16.0)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                ui.horizontal(|ui| {
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::splat(12.0), egui::Sense::hover());
                    let dot_color = if status.connecting {
                        YELLOW
                    } else if connected {
                        GREEN
                    } else {
                        RED
                    };
                    ui.painter().circle_filled(rect.center(), 6.0, dot_color);

                    let label = if status.connecting {
                        "Connecting..."
                    } else if connected {
                        "Connected to Discord"
                    } else {
                        "Not Connected"
                    };
                    ui.label(RichText::new(label).size(18.0).strong().color(TEXT));
                });

                if let Some(error) = &status.error {
                    if !connected {
                        ui.add_space(6.0);
                        Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(0xed, 0x42, 0x45, 38))
                            .stroke(Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xed, 0x42, 0x45, 90)))
                            .corner_radius(8.0)
                            .inner_margin(10.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(RichText::new(error).size(13.0).color(RED_SOFT));
                            });
                    }
                }

                if connected {
                    if let Some(user) = &status.user {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            let initial = user
                                .username
                                .chars()
                                .next()
                                .and_then(|c| c.to_uppercase().next())
                                .unwrap_or('?');
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(44.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 22.0, ACCENT);
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                initial.to_string(),
                                FontId::proportional(20.0),
                                Color32::WHITE,
                            );
                            ui.add_space(4.0);
                            ui.vertical(|ui| {
                                ui.label(RichText::new(&user.username).size(16.0).strong().color(TEXT));
                                ui.label(
                                    RichText::new(format!("#{}", user.discriminator))
                                        .size(13.0)
                                        .color(MUTED),
                                );
                            });
                        });
                    }
                }

                ui.add_space(14.0);
                let button_text = if status.connecting {
                    "Connecting..."
                } else if connected {
                    "Disconnect"
                } else {
                    "Connect to Discord"
                };
                let button_fill = if connected { RED } else { ACCENT };
                let button = egui::Button::new(
                    RichText::new(button_text)
                        .size(15.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(button_fill)
                .min_size(Vec2::new(ui.available_width(), 42.0))
                .corner_radius(10.0);

                if ui.add_enabled(!status.connecting, button).clicked() {
                    if connected {
                        self.rpc.disconnect();
                    } else {
                        self.start_connect();
                    }
                }
            });
    }

    fn start_connect(&mut self) {
        if self.config.client_id.trim().is_empty() {
            self.dialog = Some(Dialog::Message {
                title: "Client ID Required".to_string(),
                body: "Please enter a Discord Client ID in the Settings tab first.".to_string(),
            });
            return;
        }
        self.rpc.connect(self.config.clone());
    }

    fn activity_preview(&mut self, ui: &mut egui::Ui) {
        let activity = &self.config.activity;

        Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(16.0)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("Current Activity").size(16.0).strong().color(TEXT));
                ui.add_space(8.0);

                preview_row(
                    ui,
                    "Client ID",
                    if self.config.client_id.is_empty() {
                        "-"
                    } else {
                        &self.config.client_id
                    },
                    true,
                );
                preview_row(ui, "Game Name", &activity.name, false);
                preview_row(ui, "Image Key", &activity.large_image_key, true);
                preview_row(ui, "Details", &activity.details, false);
                preview_row(
                    ui,
                    "URL",
                    if activity.url.is_empty() {
                        "-"
                    } else {
                        &activity.url
                    },
                    false,
                );
                preview_row(ui, "State", &activity.state, false);
                preview_row(
                    ui,
                    "State URL",
                    if activity.state_url.is_empty() {
                        "-"
                    } else {
                        &activity.state_url
                    },
                    false,
                );
                preview_row(ui, "Start Date", &activity.start_date, false);

                if !activity.buttons.is_empty() {
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("BUTTONS")
                            .size(11.0)
                            .strong()
                            .color(MUTED),
                    );
                    ui.add_space(2.0);
                    for (index, button) in activity.buttons.iter().enumerate() {
                        Frame::new()
                            .fill(INPUT)
                            .corner_radius(8.0)
                            .inner_margin(8.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{}.", index + 1))
                                            .strong()
                                            .color(ACCENT),
                                    );
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(if button.label.is_empty() {
                                                "(empty)"
                                            } else {
                                                &button.label
                                            })
                                            .size(13.0)
                                            .color(TEXT),
                                        );
                                        ui.label(
                                            RichText::new(if button.url.is_empty() {
                                                "(empty)"
                                            } else {
                                                &button.url
                                            })
                                            .size(11.0)
                                            .color(DIM),
                                        );
                                    });
                                });
                            });
                        ui.add_space(4.0);
                    }
                }
            });
        ui.add_space(14.0);
    }

    fn info_box(&mut self, ui: &mut egui::Ui) {
        Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0, ACCENT))
            .corner_radius(16.0)
            .inner_margin(18.0)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new("How to Use").size(15.0).strong().color(TEXT));
                ui.add_space(4.0);
                ui.label(
                    RichText::new(
                        "1. Make sure the Discord application is running.\n\
                         2. In Discord Settings → Game Activity, \"Show current activity\" must be enabled.\n\
                         3. Customize your Client ID and activity details in the Settings tab.\n\
                         4. Click \"Connect to Discord\".\n\
                         5. The activity will appear on your Discord profile.",
                    )
                    .size(13.0)
                    .color(MUTED),
                );
            });
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add_space(6.0);

                section_title(
                    ui,
                    "Client ID",
                    "The application Client ID from the Discord Developer Portal. RPC will not work without it.",
                );
                text_input(
                    ui,
                    &mut self.draft.client_id,
                    "e.g. 123456789012345678",
                    false,
                );

                divider(ui);

                section_title(
                    ui,
                    "Activity Details",
                    "Information shown on your Discord profile.",
                );

                field_label(ui, "Game Name", true);
                text_input(ui, &mut self.draft.activity.name, "e.g. My Game", false);

                field_label(ui, "Large Image Key", true);
                text_input(
                    ui,
                    &mut self.draft.activity.large_image_key,
                    "e.g. large_image",
                    false,
                );
                hint(
                    ui,
                    "Name of the image uploaded under Discord Developer Portal → Rich Presence → Art Assets.",
                );

                field_label(ui, "Main Description (Details)", true);
                text_input(
                    ui,
                    &mut self.draft.activity.details,
                    "First line under the large image",
                    true,
                );

                field_label(ui, "URL (Details link)", false);
                text_input(ui, &mut self.draft.activity.url, "https://...", false);

                field_label(ui, "State", true);
                text_input(
                    ui,
                    &mut self.draft.activity.state,
                    "Second description line",
                    false,
                );

                field_label(ui, "State URL (State link)", false);
                text_input(
                    ui,
                    &mut self.draft.activity.state_url,
                    "https://...",
                    false,
                );

                field_label(ui, "Start Date", true);
                text_input(
                    ui,
                    &mut self.draft.activity.start_date,
                    "YYYY-MM-DD",
                    false,
                );
                hint(
                    ui,
                    "Start of the \"Playing for X\" counter. Format: YEAR-MONTH-DAY",
                );

                divider(ui);

                self.buttons_editor(ui);

                divider(ui);

                let save_button = egui::Button::new(
                    RichText::new("Save Settings")
                        .size(15.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(ACCENT)
                .min_size(Vec2::new(ui.available_width(), 44.0))
                .corner_radius(10.0);
                if ui.add(save_button).clicked() {
                    self.save_settings();
                }

                ui.add_space(8.0);

                let reset_button = egui::Button::new(
                    RichText::new("Reset to Defaults")
                        .size(14.0)
                        .strong()
                        .color(RED),
                )
                .fill(BG)
                .stroke(Stroke::new(1.0, RED))
                .min_size(Vec2::new(ui.available_width(), 40.0))
                .corner_radius(10.0);
                if ui.add(reset_button).clicked() {
                    self.dialog = Some(Dialog::ConfirmReset);
                }

                ui.add_space(24.0);
            });
    }

    fn buttons_editor(&mut self, ui: &mut egui::Ui) {
        section_title(
            ui,
            "Buttons",
            "Clickable buttons shown on your Discord profile. Maximum 2.",
        );

        let mut remove_index: Option<usize> = None;

        for (index, button) in self.draft.activity.buttons.iter_mut().enumerate() {
            Frame::new()
                .fill(PANEL)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(12.0)
                .inner_margin(14.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Button {}", index + 1))
                                .size(14.0)
                                .strong()
                                .color(TEXT),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("Remove").size(13.0).color(RED))
                                        .fill(Color32::TRANSPARENT),
                                )
                                .clicked()
                            {
                                remove_index = Some(index);
                            }
                        });
                    });

                    field_label(ui, "Label", false);
                    let response = TextEdit::singleline(&mut button.label)
                        .hint_text("e.g. discord.gg/community")
                        .desired_width(f32::INFINITY)
                        .show(ui)
                        .response;
                    if response.changed() {
                        button.label = button.label.chars().take(MAX_BUTTON_LABEL_CHARS).collect();
                    }
                    let char_count = button.label.chars().count();
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{char_count}/{MAX_BUTTON_LABEL_CHARS}"))
                                .size(11.0)
                                .color(DIM),
                        );
                    });

                    field_label(ui, "URL", false);
                    TextEdit::singleline(&mut button.url)
                        .hint_text("https://...")
                        .desired_width(f32::INFINITY)
                        .show(ui);
                });
            ui.add_space(8.0);
        }

        if let Some(index) = remove_index {
            self.draft.activity.buttons.remove(index);
        }

        if self.draft.activity.buttons.len() < MAX_BUTTONS {
            let add_button = egui::Button::new(
                RichText::new("+ Add Button")
                    .size(15.0)
                    .strong()
                    .color(ACCENT),
            )
            .fill(BG)
            .stroke(Stroke::new(1.0, ACCENT))
            .min_size(Vec2::new(ui.available_width(), 40.0))
            .corner_radius(10.0);
            if ui.add(add_button).clicked() {
                let id = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|duration| duration.as_millis().to_string())
                    .unwrap_or_else(|_| format!("{}", self.draft.activity.buttons.len() + 1));
                self.draft.activity.buttons.push(ButtonConfig {
                    id,
                    label: String::new(),
                    url: String::new(),
                });
            }
        }

        if self.draft.activity.buttons.is_empty() {
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "No buttons added yet. No buttons will be shown on your Discord profile.",
                )
                .size(13.0)
                .italics()
                .color(DIM),
            );
        }
    }

    fn save_settings(&mut self) {
        if self.draft.client_id.trim().is_empty() {
            self.dialog = Some(Dialog::Message {
                title: "Missing Information".to_string(),
                body: "Client ID is required.".to_string(),
            });
            return;
        }
        if self.draft.activity.name.trim().is_empty() {
            self.dialog = Some(Dialog::Message {
                title: "Missing Information".to_string(),
                body: "Game name is required.".to_string(),
            });
            return;
        }

        self.draft.activity.buttons.truncate(MAX_BUTTONS);

        match ConfigStorage::save(&self.draft) {
            Ok(()) => {
                self.config = self.draft.clone();
                if self.rpc.status().connected {
                    self.rpc.set_activity(self.config.activity.clone());
                }
                self.dialog = Some(Dialog::Message {
                    title: "Saved".to_string(),
                    body: "Your settings have been saved successfully.".to_string(),
                });
            }
            Err(error) => {
                self.dialog = Some(Dialog::Message {
                    title: "Error".to_string(),
                    body: format!("An error occurred while saving settings: {error}"),
                });
            }
        }
    }

    fn reset_settings(&mut self) {
        let defaults = ConfigStorage::reset();
        self.config = defaults.clone();
        self.draft = defaults;
        self.dialog = Some(Dialog::Message {
            title: "Reset Complete".to_string(),
            body: "Settings have been reset to default values.".to_string(),
        });
    }

    fn show_dialogs(&mut self, ctx: &egui::Context) {
        let Some(dialog) = self.dialog.take() else {
            return;
        };

        let mut keep_open = true;
        let mut reset_now = false;

        match &dialog {
            Dialog::Message { title, body } => {
                egui::Window::new(title.as_str())
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.set_min_width(320.0);
                        ui.label(RichText::new(body.as_str()).color(TEXT));
                        ui.add_space(10.0);
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let ok = egui::Button::new(
                                RichText::new("OK").strong().color(Color32::WHITE),
                            )
                            .fill(ACCENT);
                            if ui.add(ok).clicked() {
                                keep_open = false;
                            }
                        });
                    });
            }
            Dialog::ConfirmReset => {
                egui::Window::new("Reset")
                    .collapsible(false)
                    .resizable(false)
                    .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
                    .show(ctx, |ui| {
                        ui.set_min_width(320.0);
                        ui.label(
                            RichText::new(
                                "All settings will be reset to their default values. Are you sure?",
                            )
                            .color(TEXT),
                        );
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if ui.add(egui::Button::new("Cancel")).clicked() {
                                keep_open = false;
                            }
                            let reset = egui::Button::new(
                                RichText::new("Reset").strong().color(Color32::WHITE),
                            )
                            .fill(RED);
                            if ui.add(reset).clicked() {
                                keep_open = false;
                                reset_now = true;
                            }
                        });
                    });
            }
        }

        if keep_open {
            self.dialog = Some(dialog);
        }
        if reset_now {
            self.reset_settings();
        }
    }
}

impl eframe::App for RpcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let status = self.rpc.status();

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(16.0))
            .show(ui, |ui| {
                self.top_bar(ui);
                match self.tab {
                    Tab::Home => self.home_tab(ui, &status),
                    Tab::Settings => self.settings_tab(ui),
                }
            });

        self.show_dialogs(&ctx);

        let repaint_ms = if status.connecting || status.connected {
            100
        } else {
            250
        };
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));
    }
}

fn load_logo_texture(ctx: &egui::Context) -> Option<egui::TextureHandle> {
    let image = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .ok()?
        .to_rgba8();
    let size = [image.width() as usize, image.height() as usize];
    let color_image = egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw());
    Some(ctx.load_texture("app-logo", color_image, egui::TextureOptions::LINEAR))
}

fn configure_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);

    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = BG;
    visuals.window_fill = PANEL;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = egui::CornerRadius::same(12);
    visuals.extreme_bg_color = INPUT;
    visuals.faint_bg_color = PANEL;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = ACCENT;
    visuals.widgets.inactive.bg_fill = INPUT;
    visuals.widgets.inactive.weak_bg_fill = INPUT;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x4f, 0x54, 0x5c);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x4f, 0x54, 0x5c);
    visuals.widgets.active.bg_fill = ACCENT;
    visuals.widgets.active.weak_bg_fill = ACCENT;
    visuals.widgets.noninteractive.bg_fill = PANEL;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    ctx.set_visuals(visuals);

    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 10.0);
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(24.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
    });
}

fn preview_row(ui: &mut egui::Ui, label: &str, value: &str, mono: bool) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [105.0, 18.0],
            egui::Label::new(RichText::new(label).size(11.0).strong().color(MUTED)),
        );
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            let mut text = RichText::new(if value.is_empty() { "-" } else { value })
                .size(13.0)
                .color(if mono { ACCENT } else { TEXT });
            if mono {
                text = text.monospace();
            }
            ui.add(egui::Label::new(text).wrap());
        });
    });
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, BORDER);
}

fn section_title(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.label(RichText::new(title).size(18.0).strong().color(TEXT));
    ui.add_space(2.0);
    ui.label(RichText::new(description).size(13.0).color(MUTED));
    ui.add_space(4.0);
}

fn field_label(ui: &mut egui::Ui, label: &str, required: bool) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(label)
                .size(12.0)
                .strong()
                .color(MUTED),
        );
        if required {
            ui.label(RichText::new("*").size(12.0).strong().color(RED));
        }
    });
}

fn text_input(ui: &mut egui::Ui, value: &mut String, hint: &str, multiline: bool) {
    if multiline {
        TextEdit::multiline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .desired_rows(2)
            .show(ui);
    } else {
        TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .show(ui);
    }
    ui.add_space(4.0);
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(DIM));
    ui.add_space(4.0);
}

fn divider(ui: &mut egui::Ui) {
    ui.add_space(12.0);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, BORDER);
    ui.add_space(12.0);
}
