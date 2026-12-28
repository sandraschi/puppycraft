use crate::i18n::{t, tf};
use crate::theme::palette_from_skin;
use chrono::Local;
use craft_biz_ui::skins::{self, SkinPalette};
use egui::{ColorImage, RichText, ScrollArea, TextureHandle, TextureOptions, Ui};
use image::DynamicImage;
use puppycraft_core::knowledge::{
    body_language_signals, calculate_chocolate_toxicity, calculate_daily_food, calculate_tco,
    daily_routine, dog_names, first_aid_guides, insurance_checklist, quiz_questions,
    senior_care_tips, separation_training_plan, starter_kit_items, toxic_substances,
};
use puppycraft_core::models::DogSize;
use puppycraft_core::photo::{apply_edits, load_image, save_edited_image, PhotoEditParams};
use puppycraft_core::store::PuppyStore;
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraToolTab {
    ToxicAndChoco,
    FoodCalc,
    CostCalc,
    StarterKit,
    BodyLanguage,
    FirstAid,
    NameFinder,
    Quiz,
    SeparationAndRoutine,
    ParksAndVet,
    InsuranceAndSenior,
}

pub struct LifeState {
    // Diary
    pub diary_dog: String,
    pub diary_title: String,
    pub diary_note: String,
    pub diary_mood: String,
    pub diary_tag: String,
    pub diary_weight: String,
    pub diary_msg: String,

    // Sitter Calendar
    pub sit_dog: String,
    pub sit_name: String,
    pub sit_relation: String,
    pub sit_start: String,
    pub sit_end: String,
    pub sit_feeding: String,
    pub sit_walk: String,
    pub sit_emergency: String,
    pub sit_msg: String,
    pub handoff_preview: Option<String>,

    // Photo tool
    pub photo_src_path: Option<PathBuf>,
    pub photo_raw: Option<DynamicImage>,
    pub photo_params: PhotoEditParams,
    pub photo_texture: Option<TextureHandle>,
    pub photo_caption: String,
    pub photo_msg: String,

    // Extra tools
    pub extra_tab: ExtraToolTab,
    pub choco_weight_kg: f32,
    pub choco_grams: f32,
    pub choco_type: String,
    pub food_weight_kg: f32,
    pub food_stage: String,
    pub food_activity: String,
    pub tco_size: DogSize,
    pub tco_insurance: bool,
    pub quiz_answers: [Option<usize>; 5],
    pub routine_stage: String,

    // Parks & Vet forms
    pub park_name: String,
    pub park_city: String,
    pub park_fenced: bool,
    pub park_water: bool,
    pub park_notes: String,
    pub vet_clinic: String,
    pub vet_reason: String,
    pub vet_meds: String,
    pub vet_cost: String,
}

impl Default for LifeState {
    fn default() -> Self {
        let today = Local::now().format("%Y-%m-%d").to_string();
        Self {
            diary_dog: "Beppo".into(),
            diary_title: String::new(),
            diary_note: String::new(),
            diary_mood: "Fröhlich".into(),
            diary_tag: "Alltag".into(),
            diary_weight: String::new(),
            diary_msg: String::new(),

            sit_dog: "Beppo".into(),
            sit_name: String::new(),
            sit_relation: "Partner / Verwandte".into(),
            sit_start: today.clone(),
            sit_end: today,
            sit_feeding: "180g morgens & abends, frisches Wasser".into(),
            sit_walk: "3x täglich Gassi, im Park Schleppleine".into(),
            sit_emergency: "Tierarzt +43 1 555 0199".into(),
            sit_msg: String::new(),
            handoff_preview: None,

            photo_src_path: None,
            photo_raw: None,
            photo_params: PhotoEditParams::default(),
            photo_texture: None,
            photo_caption: "Mein Hundsi".into(),
            photo_msg: String::new(),

            extra_tab: ExtraToolTab::ToxicAndChoco,
            choco_weight_kg: 10.0,
            choco_grams: 30.0,
            choco_type: "dark_70".into(),
            food_weight_kg: 10.0,
            food_stage: "adult".into(),
            food_activity: "normal".into(),
            tco_size: DogSize::Medium,
            tco_insurance: true,
            quiz_answers: [None; 5],
            routine_stage: "puppy".into(),
            park_name: String::new(),
            park_city: "Wien".into(),
            park_fenced: true,
            park_water: true,
            park_notes: String::new(),
            vet_clinic: "Tierklinik Wien".into(),
            vet_reason: String::new(),
            vet_meds: String::new(),
            vet_cost: "50".into(),
        }
    }
}

pub fn ui_diary(ui: &mut Ui, st: &mut LifeState, store: &Arc<PuppyStore>, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Hundsi-Tagebuch (Meilensteine, Gewicht & Alltag)"));

    skins::skin_card(ui, skin_pal, |ui| {
        ui.label(RichText::new(t("Neuer Tagebuch-Eintrag")).strong());
        egui::Grid::new("diary_form").num_columns(2).show(ui, |ui| {
            ui.label(t("Hund:"));
            ui.text_edit_singleline(&mut st.diary_dog);
            ui.end_row();
            ui.label(t("Titel:"));
            ui.text_edit_singleline(&mut st.diary_title);
            ui.end_row();
            ui.label(t("Stimmung / Tag:"));
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut st.diary_mood);
                ui.text_edit_singleline(&mut st.diary_tag);
            });
            ui.end_row();
            ui.label(t("Gewicht (kg, optional):"));
            ui.text_edit_singleline(&mut st.diary_weight);
            ui.end_row();
            ui.label(t("Notiz:"));
            ui.text_edit_multiline(&mut st.diary_note);
            ui.end_row();
        });
        if ui.button(t("Eintrag speichern")).clicked() {
            let today = Local::now().format("%Y-%m-%d").to_string();
            let weight = st.diary_weight.trim().replace(',', ".").parse::<f32>().ok();
            match store.add_diary(
                &st.diary_dog,
                &today,
                &st.diary_title,
                &st.diary_note,
                &st.diary_mood,
                &st.diary_tag,
                weight,
                None,
            ) {
                Ok(_) => {
                    st.diary_msg = t("Tagebuch-Eintrag gespeichert!");
                    st.diary_title.clear();
                    st.diary_note.clear();
                }
                Err(e) => st.diary_msg = tf("Fehler: {err}", &[("err", &e.to_string())]),
            }
        }
        if !st.diary_msg.is_empty() {
            ui.label(RichText::new(&st.diary_msg).color(pal.good));
        }
    });

    ui.add_space(6.0);
    if let Ok(entries) = store.list_diary(50) {
        let weights: Vec<(String, f32)> = entries
            .iter()
            .rev()
            .filter_map(|e| e.weight_kg.map(|w| (e.date.clone(), w)))
            .collect();
        if weights.len() >= 2 {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(RichText::new(t("Gewichtskurve (kg)")).strong());
                let (rect, _) = ui.allocate_exact_size(
                    egui::vec2(ui.available_width().min(500.0), 64.0),
                    egui::Sense::hover(),
                );
                let min_w = weights.iter().map(|x| x.1).fold(f32::INFINITY, f32::min) - 0.5;
                let max_w = weights
                    .iter()
                    .map(|x| x.1)
                    .fold(f32::NEG_INFINITY, f32::max)
                    + 0.5;
                let span = (max_w - min_w).max(0.5);
                let pts: Vec<egui::Pos2> = weights
                    .iter()
                    .enumerate()
                    .map(|(i, (_, w))| {
                        let frac = i as f32 / (weights.len() - 1) as f32;
                        let x = rect.left() + 8.0 + frac * (rect.width() - 16.0);
                        let y =
                            rect.bottom() - 8.0 - ((*w - min_w) / span) * (rect.height() - 16.0);
                        egui::pos2(x, y)
                    })
                    .collect();
                let painter = ui.painter();
                painter.add(egui::Shape::line(
                    pts.clone(),
                    egui::Stroke::new(2.0, pal.good),
                ));
                for pt in pts {
                    painter.circle_filled(pt, 3.5, pal.accent);
                }
            });
            ui.add_space(4.0);
        }
        ScrollArea::vertical().show(ui, |ui| {
            for e in entries {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&e.date).color(pal.text_muted));
                        ui.label(RichText::new(&e.title).strong());
                        ui.label(format!("[{} | {}]", e.tag, e.mood));
                        if let Some(w) = e.weight_kg {
                            ui.label(format!("({w:.1} kg)"));
                        }
                    });
                    ui.label(&e.note);
                });
                ui.add_space(4.0);
            }
        });
    }
}

pub fn ui_calendar(
    ui: &mut Ui,
    st: &mut LifeState,
    store: &Arc<PuppyStore>,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Kalender für Hundsi-Verleih (Partner, Oma & Verwandte)"));
    ui.label(t(
        "Plane Betreuungszeiten und generiere mit einem Klick einen Übergabe-Steckbrief.",
    ));

    skins::skin_card(ui, skin_pal, |ui| {
        egui::Grid::new("cal_form").num_columns(2).show(ui, |ui| {
            ui.label(t("Hund:"));
            ui.text_edit_singleline(&mut st.sit_dog);
            ui.end_row();
            ui.label(t("Betreuer*in (Name):"));
            ui.text_edit_singleline(&mut st.sit_name);
            ui.end_row();
            ui.label(t("Beziehung:"));
            ui.text_edit_singleline(&mut st.sit_relation);
            ui.end_row();
            ui.label(t("Von / Bis (YYYY-MM-DD):"));
            ui.horizontal(|ui| {
                ui.text_edit_singleline(&mut st.sit_start);
                ui.label(t("bis"));
                ui.text_edit_singleline(&mut st.sit_end);
            });
            ui.end_row();
            ui.label(t("Fütterung:"));
            ui.text_edit_singleline(&mut st.sit_feeding);
            ui.end_row();
            ui.label(t("Gassi-Hinweise:"));
            ui.text_edit_singleline(&mut st.sit_walk);
            ui.end_row();
            ui.label(t("Notfall-Kontakt:"));
            ui.text_edit_singleline(&mut st.sit_emergency);
            ui.end_row();
        });
        if ui.button(t("Betreuung eintragen")).clicked() {
            match store.add_sitter_event(
                &st.sit_dog,
                &st.sit_name,
                &st.sit_relation,
                &st.sit_start,
                &st.sit_end,
                &st.sit_feeding,
                &st.sit_walk,
                &st.sit_emergency,
            ) {
                Ok(_) => {
                    st.sit_msg = t("Betreuung eingetragen!");
                    st.sit_name.clear();
                }
                Err(e) => st.sit_msg = tf("Fehler: {err}", &[("err", &e.to_string())]),
            }
        }
        if !st.sit_msg.is_empty() {
            ui.label(RichText::new(&st.sit_msg).color(pal.good));
        }
    });

    ui.add_space(6.0);
    ScrollArea::vertical().show(ui, |ui| {
        if let Ok(events) = store.list_sitter_events() {
            for ev in events {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} -> {} | {} ({}) [{}]",
                                ev.start_date,
                                ev.end_date,
                                ev.sitter_name,
                                ev.relation,
                                t(&ev.status)
                            ))
                            .strong(),
                        );
                        if ui.small_button(t("Bestätigen")).clicked() {
                            let _ = store.update_sitter_status(ev.id, "Bestätigt");
                        }
                        if ui.small_button(t("Erledigt")).clicked() {
                            let _ = store.update_sitter_status(ev.id, "Abgeschlossen");
                        }
                        if ui.small_button(t("Löschen")).clicked() {
                            let _ = store.delete_sitter_event(ev.id);
                        }
                        if ui.small_button(t("Übergabe-Steckbrief")).clicked() {
                            st.handoff_preview = Some(tf(
                                "# Hundsi Übergabe-Steckbrief: {dog}\n\n- **Betreuer*in:** {sitter} ({rel})\n- **Zeitraum:** {start} bis {end}\n- **Fütterung:** {feed}\n- **Gassi & Besonderheiten:** {walk}\n- **Tierarzt / Notfall:** {emerg}\n\n*Hinweis: Keine Weintrauben, keine Schokolade, kein Xylit füttern!*",
                                &[
                                    ("dog", &ev.dog_name),
                                    ("sitter", &ev.sitter_name),
                                    ("rel", &ev.relation),
                                    ("start", &ev.start_date),
                                    ("end", &ev.end_date),
                                    ("feed", &ev.feeding_notes),
                                    ("walk", &ev.walk_notes),
                                    ("emerg", &ev.emergency_contact),
                                ],
                            ));
                        }
                    });
                    ui.label(tf("Futter: {text}", &[("text", &ev.feeding_notes)]));
                    ui.label(tf("Gassi: {text}", &[("text", &ev.walk_notes)]));
                    ui.label(
                        RichText::new(tf("Notfall: {text}", &[("text", &ev.emergency_contact)]))
                            .color(pal.text_muted),
                    );
                });
                ui.add_space(4.0);
            }
        }
    });

    if let Some(txt) = st.handoff_preview.clone() {
        let mut open = true;
        egui::Window::new(t("Übergabe-Steckbrief für Partner/Verwandte"))
            .open(&mut open)
            .default_width(520.0)
            .show(ui.ctx(), |ui| {
                ui.monospace(&txt);
                if ui.button(t("In Zwischenablage kopieren")).clicked() {
                    ui.ctx().copy_text(txt.clone());
                }
            });
        if !open {
            st.handoff_preview = None;
        }
    }
}

fn refresh_photo_texture(ctx: &egui::Context, st: &mut LifeState) {
    let Some(raw) = st.photo_raw.as_ref() else {
        return;
    };
    let edited = apply_edits(raw, &st.photo_params);
    let rgba = edited.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    let color_img = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
    st.photo_texture = Some(ctx.load_texture("hundsi_photo", color_img, TextureOptions::LINEAR));
}

pub fn ui_photo_tool(
    ui: &mut Ui,
    st: &mut LifeState,
    store: &Arc<PuppyStore>,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Phototool für Hundsiphotos"));
    ui.label(t(
        "Lade ein Foto von deinem Hund, passe Licht/Wärme/Drehung/Zuschnitt an und speichere es.",
    ));

    let mut dirty = false;
    skins::skin_card(ui, skin_pal, |ui| {
        ui.horizontal_wrapped(|ui| {
            if ui.button(t("Foto öffnen...")).clicked() {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(t("Bilder"), &["png", "jpg", "jpeg", "webp", "bmp"])
                    .pick_file()
                {
                    match load_image(&path) {
                        Ok(img) => {
                            st.photo_src_path = Some(path);
                            st.photo_raw = Some(img);
                            st.photo_params = PhotoEditParams::default();
                            dirty = true;
                            st.photo_msg = t("Foto geladen.");
                        }
                        Err(e) => {
                            st.photo_msg =
                                tf("Fehler beim Laden: {err}", &[("err", &e.to_string())])
                        }
                    }
                }
            }
            if ui.button(t("90 Grad drehen")).clicked() {
                st.photo_params.rotate_deg = (st.photo_params.rotate_deg + 90) % 360;
                dirty = true;
            }
            if ui.button(t("Zurücksetzen")).clicked() {
                st.photo_params = PhotoEditParams::default();
                dirty = true;
            }
            if st.photo_raw.is_some() && ui.button(t("Bearbeitetes Foto speichern...")).clicked() {
                if let Some(dest) = rfd::FileDialog::new()
                    .add_filter("PNG", &["png"])
                    .add_filter("JPEG", &["jpg", "jpeg"])
                    .set_file_name("hundsi_bearbeitet.png")
                    .save_file()
                {
                    if let Some(raw) = st.photo_raw.as_ref() {
                        match save_edited_image(raw, &st.photo_params, &dest) {
                            Ok(()) => {
                                let today = Local::now().format("%Y-%m-%d").to_string();
                                let _ = store.add_photo(
                                    &st.diary_dog,
                                    &dest.display().to_string(),
                                    &st.photo_caption,
                                    &today,
                                );
                                st.photo_msg = tf(
                                    "Gespeichert: {path}",
                                    &[("path", &dest.display().to_string())],
                                );
                            }
                            Err(e) => {
                                st.photo_msg =
                                    tf("Speicherfehler: {err}", &[("err", &e.to_string())])
                            }
                        }
                    }
                }
            }
        });

        ui.horizontal_wrapped(|ui| {
            if ui
                .add(
                    egui::Slider::new(&mut st.photo_params.brightness, -50..=50)
                        .text(t("Helligkeit")),
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .add(
                    egui::Slider::new(&mut st.photo_params.contrast, -40.0..=40.0)
                        .text(t("Kontrast")),
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .add(
                    egui::Slider::new(&mut st.photo_params.warmth, -30..=30)
                        .text(t("Wärme (Golden Glow)")),
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .add(
                    egui::Slider::new(&mut st.photo_params.crop_scale, 0.4..=1.0)
                        .text(t("Zoom/Crop")),
                )
                .changed()
            {
                dirty = true;
            }
            if ui
                .checkbox(&mut st.photo_params.polaroid_frame, t("Polaroid-Rahmen"))
                .changed()
            {
                dirty = true;
            }
        });

        ui.horizontal(|ui| {
            ui.label(t("Bildunterschrift:"));
            ui.text_edit_singleline(&mut st.photo_caption);
        });
    });

    if dirty {
        refresh_photo_texture(ui.ctx(), st);
    }

    if !st.photo_msg.is_empty() {
        ui.label(RichText::new(&st.photo_msg).color(pal.good));
    }

    ui.separator();
    if let Some(tex) = st.photo_texture.as_ref() {
        let avail = ui.available_size();
        let tex_size = tex.size_vec2();
        let scale = (avail.x / tex_size.x)
            .min((avail.y - 110.0).max(120.0) / tex_size.y)
            .min(1.0);
        ui.image((tex.id(), tex_size * scale));
    } else {
        ui.label(
            RichText::new(t(
                "Noch kein Foto geöffnet. Klicke oben auf 'Foto öffnen...'.",
            ))
            .color(pal.text_muted),
        );
    }

    if let Ok(photos) = store.list_photos() {
        if !photos.is_empty() {
            ui.separator();
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(RichText::new(t("Gespeicherte Hundsi-Galerie")).strong());
                for p in photos.iter().take(5) {
                    ui.horizontal(|ui| {
                        ui.label(format!("{} - {} ({})", p.date, p.caption, p.file_path));
                        if ui.small_button(t("Laden")).clicked() {
                            let pb = PathBuf::from(&p.file_path);
                            if let Ok(img) = load_image(&pb) {
                                st.photo_src_path = Some(pb);
                                st.photo_raw = Some(img);
                                st.photo_params = PhotoEditParams::default();
                                refresh_photo_texture(ui.ctx(), st);
                            }
                        }
                    });
                }
            });
        }
    }
}

fn sel_str(ui: &mut Ui, current: &mut String, value: &str, label: &str) {
    ui.selectable_value(current, value.to_string(), t(label));
}

pub fn ui_extra_tools(
    ui: &mut Ui,
    st: &mut LifeState,
    store: &Arc<PuppyStore>,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t(
        "Mehr Hundsi-Werkzeuge (20+ Features für Alltag & Vorbereitung)",
    ));
    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::ToxicAndChoco,
            t("Gift-Lexikon & Schoko"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::FoodCalc,
            t("Futter-Rechner"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::CostCalc,
            t("Kosten-Rechner"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::StarterKit,
            t("Erstausstattung"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::BodyLanguage,
            t("Körpersprache"),
        );
        ui.selectable_value(&mut st.extra_tab, ExtraToolTab::FirstAid, t("Erste Hilfe"));
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::NameFinder,
            t("Namen-Finder"),
        );
        ui.selectable_value(&mut st.extra_tab, ExtraToolTab::Quiz, t("Sachkunde-Quiz"));
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::SeparationAndRoutine,
            t("Alleinbleiben & Routine"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::ParksAndVet,
            t("Hundezonen & Tierarzt"),
        );
        ui.selectable_value(
            &mut st.extra_tab,
            ExtraToolTab::InsuranceAndSenior,
            t("Versicherung & Senioren"),
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| match st.extra_tab {
        ExtraToolTab::ToxicAndChoco => {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(RichText::new(t("Schokoladen-Notfallrechner (Theobromin)")).strong());
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::Slider::new(&mut st.choco_weight_kg, 1.5..=60.0).text(t("Hund kg")),
                    );
                    ui.add(
                        egui::Slider::new(&mut st.choco_grams, 1.0..=300.0).text(t("Schokolade g")),
                    );
                    sel_str(ui, &mut st.choco_type, "milk", "Vollmilch");
                    sel_str(ui, &mut st.choco_type, "dark", "Dunkel (~50%)");
                    sel_str(ui, &mut st.choco_type, "dark_70", "Zartbitter 70%+");
                    sel_str(ui, &mut st.choco_type, "baking", "Backkakao");
                });
                let res = calculate_chocolate_toxicity(
                    st.choco_weight_kg,
                    st.choco_grams,
                    &st.choco_type,
                );
                let col = if res.mg_per_kg >= 40.0 {
                    pal.danger
                } else if res.mg_per_kg >= 15.0 {
                    pal.warn
                } else {
                    pal.good
                };
                ui.horizontal_wrapped(|ui| {
                    skins::status_led(ui, col);
                    ui.colored_label(
                        col,
                        tf(
                            "{sev} - {total} mg Theobromin gesamt ({per_kg} mg/kg)",
                            &[
                                ("sev", &t(&res.severity)),
                                ("total", &format!("{:.1}", res.total_theobromine_mg)),
                                ("per_kg", &format!("{:.1}", res.mg_per_kg)),
                            ],
                        ),
                    );
                });
                ui.label(t(&res.advice));
            });
            ui.add_space(6.0);
            for tox in toxic_substances() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(
                        RichText::new(format!("{} - {}", t(&tox.name), t(&tox.danger_level)))
                            .strong(),
                    );
                    ui.label(tf("Dosis: {dose}", &[("dose", &t(&tox.toxic_dose))]));
                    ui.label(tf("Symptome: {sym}", &[("sym", &t(&tox.symptoms))]));
                    ui.colored_label(pal.warn, t(&tox.action));
                });
                ui.add_space(4.0);
            }
        }
        ExtraToolTab::FoodCalc => {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::Slider::new(&mut st.food_weight_kg, 1.5..=70.0)
                            .text(t("Gewicht kg")),
                    );
                    sel_str(ui, &mut st.food_stage, "puppy_young", "Welpe (bis 4 Mo)");
                    sel_str(ui, &mut st.food_stage, "puppy_older", "Junghund (4-12 Mo)");
                    sel_str(ui, &mut st.food_stage, "adult", "Erwachsen");
                    sel_str(ui, &mut st.food_stage, "senior", "Senior");
                    sel_str(ui, &mut st.food_activity, "low", "Ruhig");
                    sel_str(ui, &mut st.food_activity, "normal", "Normal");
                    sel_str(ui, &mut st.food_activity, "high", "Sportlich");
                });
                let (kcal, dry_g, _note) =
                    calculate_daily_food(st.food_weight_kg, &st.food_stage, &st.food_activity);
                let w = f64::from(st.food_weight_kg.max(1.0));
                let barf_g = match st.food_stage.as_str() {
                    "puppy_young" | "puppy_older" => (w * 50.0).round() as u16,
                    _ => (w * 25.0).round() as u16,
                };
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tf(
                        "Richtwert ca. {kcal} kcal/Tag (~{dry} g Trockenfutter ODER ~{barf} g Frischfutter/BARF). Leckerlis abziehen!",
                        &[
                            ("kcal", &kcal.to_string()),
                            ("dry", &dry_g.to_string()),
                            ("barf", &barf_g.to_string()),
                        ],
                    ))
                    .strong()
                    .size(15.0),
                );
            });
        }
        ExtraToolTab::CostCalc => {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut st.tco_size, DogSize::Small, t("Klein"));
                    ui.selectable_value(&mut st.tco_size, DogSize::Medium, t("Mittel"));
                    ui.selectable_value(&mut st.tco_size, DogSize::Large, t("Groß"));
                    ui.selectable_value(&mut st.tco_size, DogSize::Giant, t("Riese"));
                    ui.checkbox(&mut st.tco_insurance, t("Inkl. OP-/Krankenversicherung"));
                });
                let (setup, monthly, buf) = calculate_tco(st.tco_size, st.tco_insurance);
                ui.add_space(4.0);
                ui.label(tf(
                    "Erstausstattung (einmalig): ~{eur} EUR",
                    &[("eur", &setup.to_string())],
                ));
                ui.label(tf(
                    "Laufende Kosten pro Monat: ~{eur} EUR (Futter, Steuer, Haftpflicht, Rücklage)",
                    &[("eur", &monthly.to_string())],
                ));
                ui.label(tf(
                    "Empfohlener Notfall-Puffer (Tierklinik): {eur} EUR",
                    &[("eur", &buf.to_string())],
                ));
            });
        }
        ExtraToolTab::StarterKit => {
            skins::skin_card(ui, skin_pal, |ui| {
                for (item, why) in starter_kit_items() {
                    ui.label(format!("- {} - {}", t(item), t(why)));
                }
            });
        }
        ExtraToolTab::BodyLanguage => {
            for (sig, meaning) in body_language_signals() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(sig)).strong());
                    ui.label(t(meaning));
                });
                ui.add_space(4.0);
            }
        }
        ExtraToolTab::FirstAid => {
            for (title, guide) in first_aid_guides() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(title)).strong().color(pal.danger));
                    ui.label(t(guide));
                });
                ui.add_space(4.0);
            }
        }
        ExtraToolTab::NameFinder => {
            skins::skin_card(ui, skin_pal, |ui| {
                for (name, style, desc) in dog_names() {
                    ui.label(format!("- {} [{}] - {}", name, t(style), t(desc)));
                }
            });
        }
        ExtraToolTab::Quiz => {
            let qs = quiz_questions();
            for (qi, (q, opts, correct, expl)) in qs.iter().enumerate() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(format!("{}. {}", qi + 1, t(q))).strong());
                    for (oi, opt) in opts.iter().enumerate() {
                        let chosen = st.quiz_answers[qi] == Some(oi);
                        if ui.radio(chosen, t(opt)).clicked() {
                            st.quiz_answers[qi] = Some(oi);
                        }
                    }
                    if let Some(ans) = st.quiz_answers[qi] {
                        if ans == *correct {
                            ui.colored_label(
                                pal.good,
                                tf("Richtig! {expl}", &[("expl", &t(expl))]),
                            );
                        } else {
                            ui.colored_label(
                                pal.danger,
                                tf("Nicht ganz: {expl}", &[("expl", &t(expl))]),
                            );
                        }
                    }
                });
                ui.add_space(4.0);
            }
        }
        ExtraToolTab::SeparationAndRoutine => {
            ui.label(
                RichText::new(t("Alleinbleib-Trainingsplan (5 Stufen)"))
                    .strong()
                    .size(15.0),
            );
            for (step, desc) in separation_training_plan() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(step)).strong());
                    ui.label(t(desc));
                });
                ui.add_space(4.0);
            }
            ui.separator();
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(t("Tagesroutine:")).strong());
                    sel_str(ui, &mut st.routine_stage, "puppy", "Welpe (18-20h Schlaf)");
                    sel_str(ui, &mut st.routine_stage, "adult", "Erwachsen");
                    sel_str(ui, &mut st.routine_stage, "senior", "Senior");
                });
                for (time, act) in daily_routine(&st.routine_stage) {
                    ui.label(format!("- {} - {}", time, t(act)));
                }
            });
        }
        ExtraToolTab::ParksAndVet => {
            ui.label(
                RichText::new(t("Hundezonen & Auslauf-Merkliste"))
                    .strong()
                    .size(15.0),
            );
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(t("Name:"));
                    ui.text_edit_singleline(&mut st.park_name);
                    ui.label(t("Ort:"));
                    ui.text_edit_singleline(&mut st.park_city);
                    ui.checkbox(&mut st.park_fenced, t("Eingezäunt"));
                    ui.checkbox(&mut st.park_water, t("Wasser"));
                });
                ui.horizontal(|ui| {
                    ui.label(t("Notiz:"));
                    ui.text_edit_singleline(&mut st.park_notes);
                    if ui.button(t("Hundezone speichern")).clicked()
                        && store
                            .add_park_spot(
                                &st.park_name,
                                &st.park_city,
                                st.park_fenced,
                                st.park_water,
                                5,
                                &st.park_notes,
                            )
                            .is_ok()
                    {
                        st.park_name.clear();
                        st.park_notes.clear();
                    }
                });
            });
            if let Ok(parks) = store.list_park_spots() {
                for p in parks {
                    let fence = if p.fenced {
                        t("eingezäunt")
                    } else {
                        t("offen")
                    };
                    let water = if p.water_nearby {
                        format!(", {}", t("Wasser"))
                    } else {
                        String::new()
                    };
                    ui.label(format!(
                        "- {} ({}) [{}{}] - {}",
                        p.name, p.city, fence, water, p.notes
                    ));
                }
            }

            ui.separator();
            ui.label(
                RichText::new(t("Tierarzt- & Medikamenten-Akte"))
                    .strong()
                    .size(15.0),
            );
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(t("Klinik:"));
                    ui.text_edit_singleline(&mut st.vet_clinic);
                    ui.label(t("Grund:"));
                    ui.text_edit_singleline(&mut st.vet_reason);
                    ui.label(t("Befund/Meds:"));
                    ui.text_edit_singleline(&mut st.vet_meds);
                    ui.label("EUR:");
                    ui.text_edit_singleline(&mut st.vet_cost);
                    if ui.button(t("Besuch speichern")).clicked() {
                        let today = Local::now().format("%Y-%m-%d").to_string();
                        let cost = st
                            .vet_cost
                            .trim()
                            .replace(',', ".")
                            .parse::<f32>()
                            .unwrap_or(0.0);
                        if store
                            .add_vet_visit(
                                &st.diary_dog,
                                &today,
                                &st.vet_clinic,
                                &st.vet_reason,
                                &st.vet_meds,
                                cost,
                            )
                            .is_ok()
                        {
                            st.vet_reason.clear();
                            st.vet_meds.clear();
                        }
                    }
                });
            });
            if let Ok(visits) = store.list_vet_visits() {
                for v in visits {
                    ui.label(format!(
                        "- {} | {} ({}) - {} | {:.2} EUR",
                        v.date, v.reason, v.clinic, v.diagnosis_meds, v.cost_eur
                    ));
                }
            }
        }
        ExtraToolTab::InsuranceAndSenior => {
            ui.label(
                RichText::new(t("Versicherungs-Checkliste"))
                    .strong()
                    .size(15.0),
            );
            for (title, desc) in insurance_checklist() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(title)).strong());
                    ui.label(t(desc));
                });
                ui.add_space(4.0);
            }
            ui.add_space(6.0);
            ui.label(
                RichText::new(t("Seniorenhund-Pflege (für Oldies)"))
                    .strong()
                    .size(15.0),
            );
            for (title, desc) in senior_care_tips() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(title)).strong());
                    ui.label(t(desc));
                });
                ui.add_space(4.0);
            }
        }
    });
}
