use crate::config::{
    AppConfig, ButtonConfig, ConfigStorage, MAX_BUTTONS, MAX_BUTTON_LABEL_CHARS,
};
use crate::rpc::{RpcHandle, RpcStatus};
use crate::update::{UpdateChecker, UpdateStatus, CURRENT_VERSION};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Layout, RichText, ScrollArea, Stroke, TextEdit,
    Vec2,
};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const BG: Color32 = Color32::from_rgb(0x09, 0x09, 0x0b);
const CARD: Color32 = Color32::from_rgb(0x11, 0x11, 0x13);
const CARD_2: Color32 = Color32::from_rgb(0x18, 0x18, 0x1b);
const INPUT: Color32 = Color32::from_rgb(0x14, 0x14, 0x17);
const BORDER: Color32 = Color32::from_rgb(0x27, 0x27, 0x2a);
const SUBTLE_BORDER: Color32 = Color32::from_rgb(0x1f, 0x1f, 0x23);
const TEXT: Color32 = Color32::from_rgb(0xfa, 0xfa, 0xfa);
const MUTED: Color32 = Color32::from_rgb(0xa1, 0xa1, 0xaa);
const DIM: Color32 = Color32::from_rgb(0x71, 0x71, 0x7a);
const GREEN: Color32 = Color32::from_rgb(0x4a, 0xde, 0x80);
const RED: Color32 = Color32::from_rgb(0xf8, 0x71, 0x71);
const YELLOW: Color32 = Color32::from_rgb(0xfa, 0xcc, 0x15);
const BLUE: Color32 = Color32::from_rgb(0x60, 0xa5, 0xfa);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Home,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ToastKind {
    Success,
    Error,
    Info,
}

#[derive(Clone)]
struct Toast {
    message: String,
    kind: ToastKind,
    created_at: Instant,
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
    toast: Option<Toast>,
    confirm_reset: bool,
    last_connected: bool,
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
            toast: None,
            confirm_reset: false,
            last_connected: false,
        }
    }

    fn notify(&mut self, kind: ToastKind, message: impl Into<String>) {
        self.toast = Some(Toast {
            message: message.into(),
            kind,
            created_at: Instant::now(),
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);
        let mut select_home = false;
        let mut select_settings = false;

        ui.horizontal(|ui| {
            if let Some(logo) = &self.logo {
                ui.add(egui::Image::new((logo.id(), Vec2::splat(26.0))).corner_radius(6.0));
            }
            ui.label(RichText::new("DRPC").size(17.0).strong().color(TEXT));

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if nav_button(ui, "Settings", self.tab == Tab::Settings) {
                    select_settings = true;
                }
                if nav_button(ui, "Overview", self.tab == Tab::Home) {
                    select_home = true;
                }
            });
        });

        if select_settings {
            self.tab = Tab::Settings;
        }
        if select_home {
            self.tab = Tab::Home;
        }

        ui.add_space(8.0);
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 0.0, SUBTLE_BORDER);
        ui.add_space(2.0);
    }

    fn home_tab(&mut self, ui: &mut egui::Ui, status: &RpcStatus) {
        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.add_space(18.0);
                page_header(ui, "Overview", "Manage your Discord Rich Presence.");
                ui.add_space(18.0);
                self.status_card(ui, status);
                self.activity_preview(ui);
                self.update_card(ui);
                self.info_card(ui);
                ui.add_space(24.0);
            });
    }

    fn status_card(&mut self, ui: &mut egui::Ui, status: &RpcStatus) {
        let connected = status.connected;
        let mut connect_clicked = false;
        let mut disconnect_clicked = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(RichText::new("CONNECTION").size(10.0).strong().color(DIM));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let (label, color) = if status.connecting {
                        ("Connecting", YELLOW)
                    } else if connected {
                        ("Connected", GREEN)
                    } else {
                        ("Disconnected", MUTED)
                    };
                    ui.label(RichText::new(label).size(12.0).color(MUTED));
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                    ui.painter().circle_filled(rect.center(), 4.0, color);
                });
            });

            ui.add_space(12.0);

            if connected {
                if let Some(user) = &status.user {
                    ui.horizontal(|ui| {
                        let initial = user
                            .username
                            .chars()
                            .next()
                            .and_then(|c| c.to_uppercase().next())
                            .unwrap_or('?');
                        let (rect, _) =
                            ui.allocate_exact_size(Vec2::splat(40.0), egui::Sense::hover());
                        ui.painter().circle_filled(rect.center(), 20.0, CARD_2);
                        ui.painter().circle_stroke(rect.center(), 20.0, Stroke::new(1.0, BORDER));
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            initial.to_string(),
                            FontId::proportional(16.0),
                            TEXT,
                        );
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&user.username).size(18.0).strong().color(TEXT),
                            );
                            ui.label(
                                RichText::new(format!("#{}", user.discriminator))
                                    .size(12.0)
                                    .color(DIM),
                            );
                        });
                    });
                } else {
                    ui.label(RichText::new("Connected to Discord").size(20.0).strong().color(TEXT));
                }
            } else if status.connecting {
                ui.label(RichText::new("Connecting...").size(20.0).strong().color(TEXT));
                ui.label(
                    RichText::new("Looking for a running Discord client.")
                        .size(12.0)
                        .color(MUTED),
                );
            } else {
                ui.label(RichText::new("Not connected").size(20.0).strong().color(TEXT));
                ui.label(
                    RichText::new("Connect to display your Rich Presence on Discord.")
                        .size(12.0)
                        .color(MUTED),
                );
            }

            if let Some(error) = &status.error {
                ui.add_space(12.0);
                Frame::new()
                    .fill(Color32::from_rgb(0x1d, 0x12, 0x12))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0x5b, 0x21, 0x21)))
                    .corner_radius(10.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(RichText::new(error).size(12.0).color(RED));
                    });
            }

            ui.add_space(16.0);
            if connected {
                if danger_button(ui, "Disconnect").clicked() {
                    disconnect_clicked = true;
                }
            } else {
                let label = if status.connecting {
                    "Connecting..."
                } else {
                    "Connect to Discord"
                };
                if primary_button_enabled(ui, label, !status.connecting).clicked() {
                    connect_clicked = true;
                }
            }
        });

        if disconnect_clicked {
            self.rpc.disconnect();
        }
        if connect_clicked {
            self.start_connect();
        }
        ui.add_space(14.0);
    }

    fn start_connect(&mut self) {
        if self.config.client_id.trim().is_empty() {
            self.notify(
                ToastKind::Error,
                "Client ID is required. Add one in Settings first.",
            );
            return;
        }
        self.rpc.connect(self.config.clone());
    }

    fn activity_preview(&mut self, ui: &mut egui::Ui) {
        let activity = &self.config.activity;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(RichText::new("Current Activity").size(15.0).strong().color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, "PREVIEW");
                });
            });
            ui.add_space(8.0);

            preview_row(
                ui,
                "Client ID",
                if self.config.client_id.is_empty() {
                    "-"
                } else {
                    &self.config.client_id
                },
            );
            preview_row(ui, "Game Name", &activity.name);
            preview_row(ui, "Image Key", &activity.large_image_key);
            preview_row(ui, "Details", &activity.details);
            preview_row(
                ui,
                "URL",
                if activity.url.is_empty() {
                    "-"
                } else {
                    &activity.url
                },
            );
            preview_row(ui, "State", &activity.state);
            preview_row(
                ui,
                "State URL",
                if activity.state_url.is_empty() {
                    "-"
                } else {
                    &activity.state_url
                },
            );
            preview_row(ui, "Start Date", &activity.start_date);

            if activity.buttons.is_empty() {
                preview_row(ui, "Buttons", "None");
            } else {
                ui.add_space(8.0);
                ui.label(RichText::new("BUTTONS").size(10.0).strong().color(DIM));
                ui.add_space(4.0);
                for (index, button) in activity.buttons.iter().enumerate() {
                    Frame::new()
                        .fill(INPUT)
                        .stroke(Stroke::new(1.0, SUBTLE_BORDER))
                        .corner_radius(10.0)
                        .inner_margin(10.0)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("{}", index + 1))
                                        .size(12.0)
                                        .color(DIM),
                                );
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new(if button.label.is_empty() {
                                            "(empty)"
                                        } else {
                                            &button.label
                                        })
                                        .size(12.0)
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
                    ui.add_space(6.0);
                }
            }
        });
        ui.add_space(14.0);
    }

    fn update_card(&mut self, ui: &mut egui::Ui) {
        let update_status = self.updates.status();
        let checking = update_status == UpdateStatus::Checking;
        let mut check_clicked = false;
        let mut open_url: Option<String> = None;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());

            ui.horizontal(|ui| {
                ui.label(RichText::new("Updates").size(15.0).strong().color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    pill(ui, &format!("v{CURRENT_VERSION}"));
                });
            });
            ui.add_space(8.0);

            match &update_status {
                UpdateStatus::Idle => {
                    ui.label(
                        RichText::new("Check GitHub Releases for the latest version.")
                            .size(12.0)
                            .color(MUTED),
                    );
                }
                UpdateStatus::Checking => {
                    ui.label(
                        RichText::new("Checking GitHub Releases...")
                            .size(12.0)
                            .color(MUTED),
                    );
                }
                UpdateStatus::UpToDate { latest } => {
                    ui.label(
                        RichText::new(format!("You are up to date ({latest})."))
                            .size(12.0)
                            .color(GREEN),
                    );
                }
                UpdateStatus::Available { latest, url } => {
                    ui.label(
                        RichText::new(format!("Update available: {latest}"))
                            .size(12.0)
                            .strong()
                            .color(YELLOW),
                    );
                    ui.add_space(10.0);
                    if primary_button(ui, "Open Releases Page").clicked() {
                        open_url = Some(url.clone());
                    }
                    ui.add_space(8.0);
                }
                UpdateStatus::Error(error) => {
                    ui.label(RichText::new(error).size(12.0).color(RED));
                }
            }

            ui.add_space(10.0);
            let label = if checking {
                "Checking..."
            } else {
                "Check for Updates"
            };
            if secondary_button_enabled(ui, label, !checking).clicked() {
                check_clicked = true;
            }
        });

        if let Some(url) = open_url {
            let _ = webbrowser::open(&url);
        }
        if check_clicked {
            self.updates.check();
        }
        ui.add_space(14.0);
    }

    fn info_card(&mut self, ui: &mut egui::Ui) {
        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new("Getting started").size(15.0).strong().color(TEXT));
            ui.add_space(6.0);

            let steps = [
                "Keep the Discord desktop app running.",
                "Enable Settings → Game Activity → Show current activity.",
                "Add your Client ID and activity details in Settings.",
                "Return to Overview and connect.",
            ];
            for (index, step) in steps.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{}", index + 1))
                            .size(11.0)
                            .color(DIM),
                    );
                    ui.label(RichText::new(*step).size(12.0).color(MUTED));
                });
                ui.add_space(2.0);
            }
        });
        ui.add_space(14.0);
    }

    fn settings_tab(&mut self, ui: &mut egui::Ui) {
        let mut save_clicked = false;
        let mut reset_clicked = false;
        let mut cancel_reset = false;
        let mut confirm_reset_now = false;

        ScrollArea::vertical()
            .auto_shrink([false; 2])
            .show(ui, |ui| {
                ui.add_space(18.0);
                page_header(ui, "Settings", "Customize your Rich Presence details.");
                ui.add_space(18.0);

                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_heading(
                        ui,
                        "Connection",
                        "Application Client ID from the Discord Developer Portal.",
                    );
                    field_label(ui, "Client ID", true);
                    styled_input(ui, &mut self.draft.client_id, "123456789012345678", false);
                });
                ui.add_space(14.0);

                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    section_heading(
                        ui,
                        "Activity",
                        "Information shown on your Discord profile.",
                    );

                    field_label(ui, "Game Name", true);
                    styled_input(ui, &mut self.draft.activity.name, "e.g. My Game", false);

                    field_label(ui, "Large Image Key", true);
                    styled_input(
                        ui,
                        &mut self.draft.activity.large_image_key,
                        "e.g. large_image",
                        false,
                    );
                    hint(
                        ui,
                        "Asset key under Developer Portal → Rich Presence → Art Assets.",
                    );

                    field_label(ui, "Main Description (Details)", true);
                    styled_input(
                        ui,
                        &mut self.draft.activity.details,
                        "First line under the large image",
                        true,
                    );

                    field_label(ui, "URL (Details link)", false);
                    styled_input(ui, &mut self.draft.activity.url, "https://...", false);

                    field_label(ui, "State", true);
                    styled_input(
                        ui,
                        &mut self.draft.activity.state,
                        "Second description line",
                        false,
                    );

                    field_label(ui, "State URL (State link)", false);
                    styled_input(ui, &mut self.draft.activity.state_url, "https://...", false);

                    field_label(ui, "Start Date", true);
                    styled_input(
                        ui,
                        &mut self.draft.activity.start_date,
                        "YYYY-MM-DD",
                        false,
                    );
                    hint(ui, "Start of the \"Playing for X\" counter.");
                });
                ui.add_space(14.0);

                self.buttons_card(ui);
                ui.add_space(14.0);

                card_frame().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if primary_button(ui, "Save Settings").clicked() {
                        save_clicked = true;
                    }
                    ui.add_space(10.0);

                    if self.confirm_reset {
                        Frame::new()
                            .fill(Color32::from_rgb(0x18, 0x11, 0x11))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(0x5b, 0x21, 0x21)))
                            .corner_radius(12.0)
                            .inner_margin(14.0)
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    RichText::new(
                                        "Reset all settings to their default values?",
                                    )
                                    .size(12.0)
                                    .color(TEXT),
                                );
                                ui.add_space(10.0);
                                ui.horizontal(|ui| {
                                    let cancel = egui::Button::new(
                                        RichText::new("Cancel").size(12.0).color(TEXT),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::new(1.0, BORDER))
                                    .corner_radius(16.0);
                                    if ui.add(cancel).clicked() {
                                        cancel_reset = true;
                                    }
                                    let reset = egui::Button::new(
                                        RichText::new("Reset").size(13.0).color(Color32::WHITE),
                                    )
                                    .fill(Color32::from_rgb(0x7f, 0x1d, 0x1d))
                                    .stroke(Stroke::new(1.0, RED))
                                    .corner_radius(16.0);
                                    if ui.add(reset).clicked() {
                                        confirm_reset_now = true;
                                    }
                                });
                            });
                    } else {
                        let reset_button = egui::Button::new(
                            RichText::new("Reset to Defaults").size(13.0).color(RED),
                        )
                        .fill(Color32::TRANSPARENT)
                        .stroke(Stroke::new(1.0, Color32::from_rgb(0x44, 0x1d, 0x1d)))
                        .min_size(Vec2::new(ui.available_width(), 40.0))
                        .corner_radius(20.0);
                        if ui.add(reset_button).clicked() {
                            reset_clicked = true;
                        }
                    }
                });

                ui.add_space(24.0);
            });

        if reset_clicked {
            self.confirm_reset = true;
        }
        if cancel_reset {
            self.confirm_reset = false;
        }
        if confirm_reset_now {
            self.reset_settings();
        }
        if save_clicked {
            self.save_settings();
        }
    }

    fn buttons_card(&mut self, ui: &mut egui::Ui) {
        let mut remove_index: Option<usize> = None;
        let mut add_clicked = false;

        card_frame().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Buttons").size(15.0).strong().color(TEXT));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "{}/{}",
                            self.draft.activity.buttons.len(),
                            MAX_BUTTONS
                        ))
                        .size(11.0)
                        .color(DIM),
                    );
                });
            });
            ui.label(
                RichText::new("Clickable buttons shown on your Discord profile.")
                    .size(12.0)
                    .color(MUTED),
            );
            ui.add_space(10.0);

            for (index, button) in self.draft.activity.buttons.iter_mut().enumerate() {
                Frame::new()
                    .fill(INPUT)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(12.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Button {}", index + 1))
                                    .size(13.0)
                                    .strong()
                                    .color(TEXT),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let remove = egui::Button::new(
                                    RichText::new("Remove").size(11.0).color(DIM),
                                )
                                .fill(Color32::TRANSPARENT)
                                .stroke(Stroke::new(1.0, Color32::TRANSPARENT));
                                if ui.add(remove).clicked() {
                                    remove_index = Some(index);
                                }
                            });
                        });

                        field_label(ui, "Label", false);
                        let response =
                            styled_input(ui, &mut button.label, "e.g. discord.gg/community", false);
                        if response.changed() {
                            button.label =
                                button.label.chars().take(MAX_BUTTON_LABEL_CHARS).collect();
                        }
                        let char_count = button.label.chars().count();
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!("{char_count}/{MAX_BUTTON_LABEL_CHARS}"))
                                    .size(10.0)
                                    .color(DIM),
                            );
                        });
                        ui.add_space(4.0);

                        field_label(ui, "URL", false);
                        styled_input(ui, &mut button.url, "https://...", false);
                    });
                ui.add_space(8.0);
            }

            if self.draft.activity.buttons.is_empty() {
                ui.label(
                    RichText::new("No buttons added yet.")
                        .size(12.0)
                        .italics()
                        .color(DIM),
                );
                ui.add_space(8.0);
            }

            if self.draft.activity.buttons.len() < MAX_BUTTONS {
                if secondary_button(ui, "+ Add Button").clicked() {
                    add_clicked = true;
                }
            }
        });

        if let Some(index) = remove_index {
            self.draft.activity.buttons.remove(index);
        }
        if add_clicked {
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
        ui.add_space(14.0);
    }

    fn save_settings(&mut self) {
        if self.draft.client_id.trim().is_empty() {
            self.notify(ToastKind::Error, "Client ID is required.");
            return;
        }
        if self.draft.activity.name.trim().is_empty() {
            self.notify(ToastKind::Error, "Game name is required.");
            return;
        }

        self.draft.activity.buttons.truncate(MAX_BUTTONS);

        match ConfigStorage::save(&self.draft) {
            Ok(()) => {
                self.config = self.draft.clone();
                if self.rpc.status().connected {
                    self.rpc.set_activity(self.config.activity.clone());
                }
                self.notify(ToastKind::Success, "Settings saved successfully.");
            }
            Err(error) => {
                self.notify(
                    ToastKind::Error,
                    format!("Could not save settings: {error}"),
                );
            }
        }
    }

    fn reset_settings(&mut self) {
        let defaults = ConfigStorage::reset();
        self.config = defaults.clone();
        self.draft = defaults;
        self.confirm_reset = false;
        self.notify(ToastKind::Success, "Settings reset to default values.");
    }

    #[allow(deprecated)]
    fn show_toast(&mut self, ctx: &egui::Context) {
        let Some(toast) = self.toast.clone() else {
            return;
        };
        if toast.created_at.elapsed() >= Duration::from_secs(4) || toast.message.is_empty() {
            self.toast = None;
            return;
        }

        let mut dismiss = false;
        egui::Area::new(egui::Id::new("drpc-toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, Vec2::new(0.0, -20.0))
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(0x18, 0x18, 0x1b))
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(12.0)
                    .inner_margin(12.0)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let dot_color = match toast.kind {
                                ToastKind::Success => GREEN,
                                ToastKind::Error => RED,
                                ToastKind::Info => BLUE,
                            };
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                            ui.painter().circle_filled(rect.center(), 4.0, dot_color);
                            ui.label(RichText::new(&toast.message).size(12.0).color(TEXT));
                            ui.add_space(8.0);
                            let dismiss_button = egui::Button::new(
                                RichText::new("Dismiss").size(11.0).color(DIM),
                            )
                            .fill(Color32::TRANSPARENT)
                            .stroke(Stroke::new(1.0, Color32::TRANSPARENT));
                            if ui.add(dismiss_button).clicked() {
                                dismiss = true;
                            }
                        });
                    });
            });

        if dismiss {
            self.toast = None;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
    }
}

impl eframe::App for RpcApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let status = self.rpc.status();

        if status.connected && !self.last_connected {
            self.notify(ToastKind::Success, "Connected to Discord.");
        } else if !status.connected && self.last_connected {
            self.notify(ToastKind::Info, "Disconnected from Discord.");
        }
        self.last_connected = status.connected;

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG).inner_margin(20.0))
            .show(ui, |ui| {
                self.top_bar(ui);
                match self.tab {
                    Tab::Home => self.home_tab(ui, &status),
                    Tab::Settings => self.settings_tab(ui),
                }
            });

        self.show_toast(&ctx);

        let repaint_ms = if status.connecting || status.connected || self.toast.is_some() {
            100
        } else {
            250
        };
        ctx.request_repaint_after(Duration::from_millis(repaint_ms));
    }
}

fn card_frame() -> Frame {
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(18.0)
        .inner_margin(20.0)
}

fn page_header(ui: &mut egui::Ui, title: &str, subtitle: &str) {
    ui.label(RichText::new(title).size(28.0).strong().color(TEXT));
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).size(13.0).color(MUTED));
}

fn section_heading(ui: &mut egui::Ui, title: &str, description: &str) {
    ui.label(RichText::new(title).size(15.0).strong().color(TEXT));
    ui.add_space(2.0);
    ui.label(RichText::new(description).size(12.0).color(MUTED));
    ui.add_space(12.0);
}

fn field_label(ui: &mut egui::Ui, label: &str, required: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(12.0).color(MUTED));
        if required {
            ui.label(RichText::new("*").size(12.0).color(RED));
        }
    });
    ui.add_space(4.0);
}

fn styled_input(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    multiline: bool,
) -> egui::Response {
    let frame = Frame::new()
        .fill(INPUT)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10.0)
        .inner_margin(12.0);
    let hint_text = RichText::new(hint.to_owned()).size(13.0).color(DIM);
    let edit = if multiline {
        TextEdit::multiline(value).desired_rows(2)
    } else {
        TextEdit::singleline(value)
    };
    let output = edit
        .hint_text(hint_text)
        .desired_width(f32::INFINITY)
        .font(FontId::proportional(13.0))
        .text_color(TEXT)
        .frame(frame)
        .show(ui);
    ui.add_space(8.0);
    output.response.response
}

fn hint(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).size(11.0).color(DIM));
    ui.add_space(10.0);
}

fn nav_button(ui: &mut egui::Ui, text: &str, active: bool) -> bool {
    let button = egui::Button::new(
        RichText::new(text)
            .size(12.0)
            .strong()
            .color(if active { TEXT } else { MUTED }),
    )
    .fill(if active { CARD_2 } else { Color32::TRANSPARENT })
    .stroke(Stroke::new(
        1.0,
        if active { BORDER } else { Color32::TRANSPARENT },
    ))
    .corner_radius(16.0);
    ui.add(button).clicked()
}

fn primary_button_widget(ui: &egui::Ui, text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_owned())
            .size(13.0)
            .strong()
            .color(BG),
    )
    .fill(TEXT)
    .stroke(Stroke::new(1.0, TEXT))
    .min_size(Vec2::new(ui.available_width(), 40.0))
    .corner_radius(20.0)
}

fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let button = primary_button_widget(ui, text);
    ui.add(button)
}

fn primary_button_enabled(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    let button = primary_button_widget(ui, text);
    ui.add_enabled(enabled, button)
}

fn secondary_button_widget(ui: &egui::Ui, text: &str) -> egui::Button<'static> {
    egui::Button::new(
        RichText::new(text.to_owned())
            .size(13.0)
            .strong()
            .color(TEXT),
    )
    .fill(CARD_2)
    .stroke(Stroke::new(1.0, BORDER))
    .min_size(Vec2::new(ui.available_width(), 40.0))
    .corner_radius(20.0)
}

fn secondary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let button = secondary_button_widget(ui, text);
    ui.add(button)
}

fn secondary_button_enabled(ui: &mut egui::Ui, text: &str, enabled: bool) -> egui::Response {
    let button = secondary_button_widget(ui, text);
    ui.add_enabled(enabled, button)
}

fn danger_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    let button = egui::Button::new(
        RichText::new(text.to_owned())
            .size(13.0)
            .strong()
            .color(RED),
    )
    .fill(Color32::from_rgb(0x18, 0x11, 0x11))
    .stroke(Stroke::new(1.0, Color32::from_rgb(0x5b, 0x21, 0x21)))
    .min_size(Vec2::new(ui.available_width(), 40.0))
    .corner_radius(20.0);
    ui.add(button)
}

fn pill(ui: &mut egui::Ui, text: &str) {
    Frame::new()
        .fill(CARD_2)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(10.0)
        .inner_margin(6.0)
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).color(MUTED));
        });
}

fn preview_row(ui: &mut egui::Ui, label: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [110.0, 18.0],
            egui::Label::new(RichText::new(label).size(12.0).color(MUTED)),
        );
        ui.with_layout(Layout::right_to_left(Align::TOP), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(if value.is_empty() { "-" } else { value })
                        .size(12.0)
                        .color(TEXT),
                )
                .wrap(),
            );
        });
    });
    ui.add_space(4.0);
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, SUBTLE_BORDER);
    ui.add_space(6.0);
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
    visuals.window_fill = CARD;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = egui::CornerRadius::same(14);
    visuals.extreme_bg_color = INPUT;
    visuals.faint_bg_color = CARD;
    visuals.override_text_color = Some(TEXT);
    visuals.selection.bg_fill = Color32::from_rgb(0x3f, 0x3f, 0x46);
    visuals.widgets.inactive.bg_fill = CARD_2;
    visuals.widgets.inactive.weak_bg_fill = CARD_2;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.hovered.bg_fill = Color32::from_rgb(0x22, 0x22, 0x27);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x22, 0x22, 0x27);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.active.bg_fill = Color32::from_rgb(0x2a, 0x2a, 0x30);
    visuals.widgets.active.weak_bg_fill = Color32::from_rgb(0x2a, 0x2a, 0x30);
    visuals.widgets.noninteractive.bg_fill = CARD;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    ctx.set_visuals(visuals);

    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = Vec2::new(8.0, 8.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(24.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(13.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(12.0));
    });
}
