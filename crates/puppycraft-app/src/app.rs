use crate::chat_dock::ChatDockState;
use crate::i18n::{self, t, tf};
use crate::settings_view::{ui_settings, SettingsState};
use crate::theme::{draw_paw_emblem, palette_from_skin, pill_badge};
use crate::views_advisor::{
    ui_breeders_and_rescue, ui_dogs_in_media, ui_encyclopedia, ui_matcher, AdvisorState,
};
use crate::views_care::{
    ui_behavior_problems, ui_legal_and_vaccines, ui_medical_and_insurance, ui_senior_dogs,
    ui_training_and_trainers, ui_travel, ui_working_dogs, CareState,
};
use crate::views_life::{
    ui_calendar, ui_diary, ui_extra_tools, ui_photo_tool, ExtraToolTab, LifeState,
};
use craft_biz_ui::i18n::{locale_selector, LocaleState};
use craft_biz_ui::skins::{self, SkinState};
use egui::{Key, Margin, Modifiers, RichText, ScrollArea};
use puppycraft_core::skills::skills_list;
use puppycraft_core::store::PuppyStore;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Matcher,
    Encyclopedia,
    BreedersAndRescue,
    TrainingAndTrainers,
    BehaviorProblems,
    WorkingDogs,
    SeniorDogs,
    MedicalAndInsurance,
    LegalAndVaccines,
    Travel,
    DogsInMedia,
    Diary,
    Calendar,
    PhotoTool,
    ExtraTools,
    Settings,
}

impl ActiveView {
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Matcher => "Berater & Match",
            Self::Encyclopedia => "Enzyklopädie",
            Self::BreedersAndRescue => "Züchter & Rettung",
            Self::TrainingAndTrainers => "Erziehung & Trainer",
            Self::BehaviorProblems => "Probleme (Angst & Aggression)",
            Self::WorkingDogs => "Arbeitshunde",
            Self::SeniorDogs => "Alte Hunde (Senioren)",
            Self::MedicalAndInsurance => "Medizin, Spitäler & Vers.",
            Self::LegalAndVaccines => "Recht & Impfungen",
            Self::Travel => "Reisen mit Hund",
            Self::DogsInMedia => "Hunde in Medien & Film",
            Self::Diary => "Hundsi-Tagebuch",
            Self::Calendar => "Verleih-Kalender",
            Self::PhotoTool => "Hundsi-Phototool",
            Self::ExtraTools => "Mehr Tools (20+)",
            Self::Settings => "LLM & Settings",
        }
    }

    pub fn label(self) -> String {
        t(self.label_key())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelpTab {
    QuickStart,
    Readme,
    Skills,
    Shortcuts,
}

const ZOOM_MIN: f32 = 0.65;
const ZOOM_MAX: f32 = 2.2;

pub struct PuppyCraftApp {
    pub store: Arc<PuppyStore>,
    pub active_view: ActiveView,
    pub skin: SkinState,
    pub locale: LocaleState,
    pub dark_mode: bool,
    pub zoom: f32,
    pub advisor: AdvisorState,
    pub care: CareState,
    pub life: LifeState,
    pub chat: ChatDockState,
    pub settings: SettingsState,
    pub show_docs_modal: bool,
    pub help_tab: HelpTab,
    pub show_about_modal: bool,
    pub show_shortcuts_modal: bool,
    pub show_palette_modal: bool,
    pub palette_query: String,
    pub selected_skill_idx: usize,
}

impl PuppyCraftApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        craft_biz_ui::theme::install_fonts(&cc.egui_ctx);
        let store = match PuppyStore::open_default() {
            Ok(s) => Arc::new(s),
            Err(_) => match PuppyStore::open_in_memory() {
                Ok(mem) => Arc::new(mem),
                Err(e) => {
                    eprintln!("Fatal: unable to open SQLite store: {e}");
                    std::process::exit(1);
                }
            },
        };
        let chat = ChatDockState::from_store(&store);
        let skin = SkinState::load("puppycraft");
        let dark_mode = !skin.palette().is_light;
        let locale = LocaleState::load("puppycraft");
        i18n::set_active(locale.locale.code());
        Self {
            store,
            active_view: ActiveView::Matcher,
            skin,
            locale,
            dark_mode,
            zoom: 1.0,
            advisor: AdvisorState::default(),
            care: CareState::default(),
            life: LifeState::default(),
            chat,
            settings: SettingsState::default(),
            show_docs_modal: false,
            help_tab: HelpTab::QuickStart,
            show_about_modal: false,
            show_shortcuts_modal: false,
            show_palette_modal: false,
            palette_query: String::new(),
            selected_skill_idx: 0,
        }
    }

    fn handle_shortcuts(&mut self, ctx: &egui::Context) {
        ctx.options_mut(|o| o.zoom_with_keyboard = true);
        if (ctx.zoom_factor() - self.zoom).abs() > 1e-3 {
            ctx.set_zoom_factor(self.zoom.clamp(ZOOM_MIN, ZOOM_MAX));
        }
        let wheel = ctx.input(|i| i.zoom_delta());
        if (wheel - 1.0).abs() > f32::EPSILON {
            self.zoom = (ctx.zoom_factor() * wheel).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| {
            i.consume_key(Modifiers::CTRL, Key::Equals) || i.consume_key(Modifiers::CTRL, Key::Plus)
        }) {
            self.zoom = (self.zoom * 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Minus)) {
            self.zoom = (self.zoom / 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
            ctx.set_zoom_factor(self.zoom);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::Num0)) {
            self.zoom = 1.0;
            ctx.set_zoom_factor(1.0);
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::F1)) {
            self.show_docs_modal = !self.show_docs_modal;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::J)) {
            self.chat.open = !self.chat.open;
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::CTRL, Key::K)) {
            self.show_palette_modal = !self.show_palette_modal;
        }
    }

    fn render_menu_bar(&mut self, ui: &mut egui::Ui) {
        egui::MenuBar::new().ui(ui, |ui| {
            ui.menu_button(t("File"), |ui| {
                if ui.button(t("Neu: Tagebuch-Eintrag")).clicked() {
                    self.active_view = ActiveView::Diary;
                    ui.close();
                }
                if ui.button(t("Neu: Verleih-Termin")).clicked() {
                    self.active_view = ActiveView::Calendar;
                    ui.close();
                }
                ui.separator();
                if ui.button(t("Quit")).clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });

            ui.menu_button(t("Edit"), |ui| {
                if ui.button(t("LLM & Chat-Einstellungen...")).clicked() {
                    self.active_view = ActiveView::Settings;
                    ui.close();
                }
            });

            ui.menu_button(t("View"), |ui| {
                if ui.button(t("Zoom In (Ctrl+= / Ctrl+Wheel)")).clicked() {
                    self.zoom = (self.zoom * 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
                    ui.close();
                }
                if ui.button(t("Zoom Out (Ctrl+- / Ctrl+Wheel)")).clicked() {
                    self.zoom = (self.zoom / 1.1).clamp(ZOOM_MIN, ZOOM_MAX);
                    ui.close();
                }
                if ui.button(t("Reset Zoom 100% (Ctrl+0)")).clicked() {
                    self.zoom = 1.0;
                    ui.close();
                }
            });

            ui.menu_button(t("Hund"), |ui| {
                if ui.button(t("Berater & Match")).clicked() {
                    self.active_view = ActiveView::Matcher;
                    ui.close();
                }
                if ui.button(t("Enzyklopädie (30 Rassen)")).clicked() {
                    self.active_view = ActiveView::Encyclopedia;
                    ui.close();
                }
                if ui.button(t("Züchter & Rettungshunde")).clicked() {
                    self.active_view = ActiveView::BreedersAndRescue;
                    ui.close();
                }
                if ui.button(t("Welpenerziehung & Trainer")).clicked() {
                    self.active_view = ActiveView::TrainingAndTrainers;
                    ui.close();
                }
                if ui.button(t("Recht & Impfungen")).clicked() {
                    self.active_view = ActiveView::LegalAndVaccines;
                    ui.close();
                }
                if ui.button(t("Reisen (Wien / Tokio)")).clicked() {
                    self.active_view = ActiveView::Travel;
                    ui.close();
                }
            });

            ui.menu_button(t("Werkzeuge"), |ui| {
                if ui.button(t("Gift-Lexikon & Schoko-Rechner")).clicked() {
                    self.active_view = ActiveView::ExtraTools;
                    self.life.extra_tab = ExtraToolTab::ToxicAndChoco;
                    ui.close();
                }
                if ui.button(t("Futter- & Kostenrechner")).clicked() {
                    self.active_view = ActiveView::ExtraTools;
                    self.life.extra_tab = ExtraToolTab::FoodCalc;
                    ui.close();
                }
                if ui.button(t("Hundsi-Phototool")).clicked() {
                    self.active_view = ActiveView::PhotoTool;
                    ui.close();
                }
            });

            ui.menu_button(t("Window"), |ui| {
                if ui.button(t("Chat (Ctrl+J)")).clicked() {
                    self.chat.open = !self.chat.open;
                    ui.close();
                }
                if ui.button(t("Reset Layout")).clicked() {
                    self.chat.open = true;
                    self.chat.maximized = false;
                    ui.close();
                }
            });

            ui.menu_button(t("Help"), |ui| {
                if ui.button(t("Handbuch & Kurzanleitung (F1)...")).clicked() {
                    self.help_tab = HelpTab::QuickStart;
                    self.show_docs_modal = true;
                    ui.close();
                }
                if ui.button(t("Project Files & Docs (Skills)...")).clicked() {
                    self.help_tab = HelpTab::Skills;
                    self.show_docs_modal = true;
                    ui.close();
                }
                if ui.button(t("Command Palette... (Ctrl+K)")).clicked() {
                    self.show_palette_modal = true;
                    ui.close();
                }
                if ui.button(t("Keyboard Shortcuts...")).clicked() {
                    self.show_shortcuts_modal = true;
                    ui.close();
                }
                ui.separator();
                if ui.button(t("About PuppyCraft")).clicked() {
                    self.show_about_modal = true;
                    ui.close();
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if locale_selector(ui, "puppy_top_locale", &mut self.locale.locale) {
                    self.locale.save();
                    i18n::set_active(self.locale.locale.code());
                }
                skins::skin_toolbar_controls(ui, &mut self.skin);
                if ui
                    .small_button(format!("{:.0}%", self.zoom * 100.0))
                    .on_hover_text(t("Ctrl+Wheel / Ctrl+= / Ctrl+- / Klick = Reset 100%"))
                    .clicked()
                {
                    self.zoom = 1.0;
                }
                if ui
                    .small_button(if self.chat.open {
                        t("Chat: AN")
                    } else {
                        t("Chat: AUS")
                    })
                    .clicked()
                {
                    self.chat.open = !self.chat.open;
                }
            });
        });
    }
}

impl eframe::App for PuppyCraftApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        i18n::set_active(self.locale.locale.code());
        self.skin.apply_to_ctx(&ctx);
        let skin_pal = self.skin.palette();
        self.dark_mode = !skin_pal.is_light;
        let pal = palette_from_skin(&skin_pal);
        let time_sec = ctx.input(|i| i.time) as f32;
        self.handle_shortcuts(&ctx);
        self.chat.poll(&self.store, self.active_view.label_key());
        self.settings.poll(&mut self.chat, &self.store);
        if self.chat.open_settings_requested {
            self.chat.open_settings_requested = false;
            self.chat.maximized = false;
            self.active_view = ActiveView::Settings;
        }
        if self.chat.busy
            || self.settings.scanning
            || self.settings.testing
            || self.skin.backdrop.animated()
        {
            ctx.request_repaint();
        }

        egui::Panel::top("top_menu").show(ui, |ui| {
            self.render_menu_bar(ui);
        });

        if self.chat.open && self.chat.maximized {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| {
                    skins::paint_backdrop(
                        ui,
                        &skin_pal,
                        self.skin.backdrop,
                        time_sec,
                        0.35,
                        self.skin.backdrop_intensity,
                    );
                    egui::Frame::NONE
                        .inner_margin(Margin::same(12))
                        .show(ui, |ui| {
                            self.chat
                                .ui(ui, &self.store, self.active_view.label_key(), &skin_pal);
                        });
                });
            return;
        }

        egui::Panel::left("nav_rail")
            .default_size(228.0)
            .show(ui, |ui| {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    draw_paw_emblem(ui, 30.0, pal.accent);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new("PuppyCraft")
                                .strong()
                                .size(19.0)
                                .color(pal.text_primary),
                        );
                        ui.label(
                            RichText::new(t("Hundeberatung & Alltag"))
                                .size(11.5)
                                .color(pal.text_muted),
                        );
                    });
                });
                ui.add_space(4.0);
                if let Ok(dogs) = self.store.list_dogs() {
                    if let Some(d) = dogs.first() {
                        ui.horizontal(|ui| {
                            skins::status_led(ui, pal.good);
                            pill_badge(
                                ui,
                                &format!("{} - {:.1} kg", d.name, d.weight_kg),
                                pal.accent_soft,
                                pal.accent,
                            );
                        });
                    }
                }
                ui.add_space(6.0);
                ui.separator();
                let views = [
                    ActiveView::Matcher,
                    ActiveView::Encyclopedia,
                    ActiveView::BreedersAndRescue,
                    ActiveView::TrainingAndTrainers,
                    ActiveView::BehaviorProblems,
                    ActiveView::WorkingDogs,
                    ActiveView::SeniorDogs,
                    ActiveView::MedicalAndInsurance,
                    ActiveView::LegalAndVaccines,
                    ActiveView::Travel,
                    ActiveView::DogsInMedia,
                    ActiveView::Diary,
                    ActiveView::Calendar,
                    ActiveView::PhotoTool,
                    ActiveView::ExtraTools,
                    ActiveView::Settings,
                ];
                for v in views {
                    let active = self.active_view == v;
                    let resp = ui.add_sized(
                        [ui.available_width(), 30.0],
                        egui::Button::selectable(active, RichText::new(v.label()).size(13.5)),
                    );
                    if resp.clicked() {
                        self.active_view = v;
                    }
                }
            });

        if self.chat.open {
            egui::Panel::right("chat_dock")
                .default_size(360.0)
                .min_size(280.0)
                .max_size(480.0)
                .resizable(true)
                .show(ui, |ui| {
                    self.chat
                        .ui(ui, &self.store, self.active_view.label_key(), &skin_pal);
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ui, |ui| {
                skins::paint_backdrop(
                    ui,
                    &skin_pal,
                    self.skin.backdrop,
                    time_sec,
                    0.35,
                    self.skin.backdrop_intensity,
                );
                egui::Frame::NONE
                    .inner_margin(Margin::same(12))
                    .show(ui, |ui| match self.active_view {
                        ActiveView::Matcher => ui_matcher(ui, &mut self.advisor, &skin_pal),
                        ActiveView::Encyclopedia => {
                            ui_encyclopedia(ui, &mut self.advisor, &skin_pal)
                        }
                        ActiveView::BreedersAndRescue => {
                            ui_breeders_and_rescue(ui, &mut self.advisor, &skin_pal)
                        }
                        ActiveView::TrainingAndTrainers => ui_training_and_trainers(
                            ui,
                            &mut self.care,
                            &mut self.advisor.portrait_cache,
                            &skin_pal,
                        ),
                        ActiveView::BehaviorProblems => {
                            ui_behavior_problems(ui, &mut self.advisor.portrait_cache, &skin_pal)
                        }
                        ActiveView::WorkingDogs => {
                            ui_working_dogs(ui, &mut self.advisor.portrait_cache, &skin_pal)
                        }
                        ActiveView::SeniorDogs => {
                            ui_senior_dogs(ui, &mut self.advisor.portrait_cache, &skin_pal)
                        }
                        ActiveView::MedicalAndInsurance => ui_medical_and_insurance(
                            ui,
                            &mut self.care,
                            &mut self.advisor.portrait_cache,
                            &skin_pal,
                        ),
                        ActiveView::LegalAndVaccines => ui_legal_and_vaccines(
                            ui,
                            &mut self.care,
                            &self.store,
                            &mut self.advisor.portrait_cache,
                            &skin_pal,
                        ),
                        ActiveView::Travel => {
                            ui_travel(ui, &mut self.advisor.portrait_cache, &skin_pal)
                        }
                        ActiveView::DogsInMedia => {
                            ui_dogs_in_media(ui, &mut self.advisor, &skin_pal)
                        }
                        ActiveView::Diary => ui_diary(ui, &mut self.life, &self.store, &skin_pal),
                        ActiveView::Calendar => {
                            ui_calendar(ui, &mut self.life, &self.store, &skin_pal)
                        }
                        ActiveView::PhotoTool => {
                            ui_photo_tool(ui, &mut self.life, &self.store, &skin_pal)
                        }
                        ActiveView::ExtraTools => {
                            ui_extra_tools(ui, &mut self.life, &self.store, &skin_pal)
                        }
                        ActiveView::Settings => ui_settings(
                            ui,
                            &mut self.settings,
                            &mut self.chat,
                            &self.store,
                            &mut self.skin,
                            &mut self.locale,
                        ),
                    });
            });

        if self.show_docs_modal {
            egui::Window::new(t("PuppyCraft Handbuch, Docs & Bundled Skills"))
                .open(&mut self.show_docs_modal)
                .default_width(680.0)
                .show(&ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::QuickStart,
                            t("Kurzanleitung"),
                        );
                        ui.selectable_value(&mut self.help_tab, HelpTab::Readme, "README");
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::Skills,
                            t("Bundled Skills"),
                        );
                        ui.selectable_value(
                            &mut self.help_tab,
                            HelpTab::Shortcuts,
                            t("Tastenkürzel"),
                        );
                    });
                    ui.separator();
                    ScrollArea::vertical().max_height(430.0).show(ui, |ui| match self.help_tab {
                        HelpTab::QuickStart => {
                            ui.heading(t("Willkommen bei PuppyCraft"));
                            ui.label(t("1. Berater & Match: Wohnort (Almöhi vs. Innenstadt), Familienstand (Single, Kinder, Katze), Erfahrung und Zeitbudget wählen -> Top-Rassen mit Welpen- & Erwachsenenbildern."));
                            ui.label(t("2. Enzyklopädie: 30 Rassen durchsuchen und Welpen- vs. Erwachsenen-Porträt direkt vergleichen."));
                            ui.label(t("3. Züchter, Rettung, Erziehung & Senioren: FCI/ÖKV-Checkliste, Tierschutz, Trainingspläne und Pflege im Alter."));
                            ui.label(t("4. Medizin, Spitäler & Versicherung: Rasse-Krankheiten (HD, Schliafhansl, Allergien), Notfall-Spitäler (Vetmeduni Wien, Hofheim etc.) und Haftpflicht-/OP-Versicherungen."));
                            ui.label(t("5. Recht, Impfungen & Reisen: EU-Heimtierausweis, Chippflicht, Wien vs. Tokio Regeln."));
                            ui.label(t("6. Hundsi-Tagebuch, Verleih-Kalender & Phototool: Gewicht, Impfungen, Sitter-Termine und Fotopresets."));
                            ui.label(t("7. AI Berater-Chat (Ctrl+J): Fragen zu Rassen, Erziehung oder Notfällen (z.B. Schoko-Rechner) direkt mit den gebündelten Skills stellen."));
                        }
                        HelpTab::Readme => {
                            ui.monospace(include_str!("../../../README.md"));
                        }
                        HelpTab::Skills => {
                            let skills = skills_list();
                            ui.horizontal(|ui| {
                                for (idx, s) in skills.iter().enumerate() {
                                    if ui
                                        .selectable_label(self.selected_skill_idx == idx, s.name)
                                        .clicked()
                                    {
                                        self.selected_skill_idx = idx;
                                    }
                                }
                            });
                            ui.separator();
                            if let Some(s) = skills.get(self.selected_skill_idx) {
                                ui.monospace(s.skill_md);
                            }
                        }
                        HelpTab::Shortcuts => {
                            ui.label(t("F1 - Handbuch & Kurzanleitung öffnen/schließen"));
                            ui.label(t("Ctrl+J - Hund-Berater Chat Dock ein-/ausblenden"));
                            ui.label(t("Ctrl+K - Command Palette"));
                            ui.label(t("Ctrl+Mausrad / Ctrl+= / Ctrl+- - UI Zoom rein/raus"));
                            ui.label(t("Ctrl+0 - Zoom auf 100% zurücksetzen"));
                        }
                    });
                });
        }

        if self.show_shortcuts_modal {
            egui::Window::new(t("Keyboard Shortcuts"))
                .open(&mut self.show_shortcuts_modal)
                .show(&ctx, |ui| {
                    ui.label(t("F1 - Handbuch & Kurzanleitung"));
                    ui.label(t("Ctrl+J - Hund-Berater Chat Dock"));
                    ui.label(t("Ctrl+K - Command Palette"));
                    ui.label(t("Ctrl+Wheel / Ctrl+= / Ctrl+- - Zoom In / Out"));
                    ui.label(t("Ctrl+0 - Reset Zoom (100%)"));
                });
        }

        if self.show_about_modal {
            egui::Window::new(t("About PuppyCraft"))
                .open(&mut self.show_about_modal)
                .show(&ctx, |ui| {
                    let ver = env!("CARGO_PKG_VERSION");
                    ui.heading(tf("PuppyCraft v{ver}", &[("ver", ver)]));
                    ui.label(t("Pure-Rust ArtCraft Workstation für Hundeberatung, Enzyklopädie, Erziehung, Recht, Reisen, Hundsi-Tagebuch, Verleih-Kalender & Phototool."));
                    ui.label(t("License: MIT OR Apache-2.0"));
                });
        }

        if self.show_palette_modal {
            let mut open = true;
            let mut close_palette = false;
            egui::Window::new(t("Command Palette"))
                .open(&mut open)
                .show(&ctx, |ui| {
                    ui.text_edit_singleline(&mut self.palette_query);
                    let q = self.palette_query.to_lowercase();
                    let views = [
                        ActiveView::Matcher,
                        ActiveView::Encyclopedia,
                        ActiveView::BreedersAndRescue,
                        ActiveView::TrainingAndTrainers,
                        ActiveView::BehaviorProblems,
                        ActiveView::WorkingDogs,
                        ActiveView::SeniorDogs,
                        ActiveView::MedicalAndInsurance,
                        ActiveView::LegalAndVaccines,
                        ActiveView::Travel,
                        ActiveView::DogsInMedia,
                        ActiveView::Diary,
                        ActiveView::Calendar,
                        ActiveView::PhotoTool,
                        ActiveView::ExtraTools,
                        ActiveView::Settings,
                    ];
                    for v in views {
                        let lbl = v.label();
                        if (q.is_empty() || lbl.to_lowercase().contains(&q))
                            && ui.button(lbl).clicked()
                        {
                            self.active_view = v;
                            close_palette = true;
                        }
                    }
                });
            if close_palette || !open {
                self.show_palette_modal = false;
            }
        }
    }
}
