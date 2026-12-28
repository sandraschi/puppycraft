use crate::theme::{card_frame, draw_breed_portrait, hero_header, palette, pill_badge, stat_bar};
use egui::{Color32, ColorImage, RichText, ScrollArea, TextureHandle, TextureOptions, Ui};
use puppycraft_core::encyclopedia::{all_breeds, match_breeds};
use puppycraft_core::knowledge::{
    breeder_red_flags, breeders, cuddly_trap_breeds, media_dogs, rescue_foreign_checklist,
    rescue_orgs,
};
use puppycraft_core::models::{Breed, DogSize, LivingType, MatchProfile};
use std::collections::HashMap;
use std::path::PathBuf;

pub type PortraitCache = HashMap<String, (Option<TextureHandle>, Option<TextureHandle>)>;

include!(concat!(env!("OUT_DIR"), "/embedded_breeds.rs"));

fn load_breed_texture(ctx: &egui::Context, breed_id: &str, suffix: &str) -> Option<TextureHandle> {
    let fname = format!("{breed_id}_{suffix}.jpg");
    if let Some(bytes) = embedded_breed_bytes(&fname) {
        if let Ok(img) = image::load_from_memory(bytes) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            return Some(ctx.load_texture(
                format!("puppy_{breed_id}_{suffix}"),
                color,
                TextureOptions::LINEAR,
            ));
        }
    }
    let mut candidates = vec![
        PathBuf::from("assets/breeds").join(&fname),
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../assets/breeds")
            .join(&fname),
    ];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("assets/breeds").join(&fname));
        }
    }
    for path in candidates {
        if let Ok(img) = image::open(&path) {
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let color = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            return Some(ctx.load_texture(
                format!("puppy_{breed_id}_{suffix}"),
                color,
                TextureOptions::LINEAR,
            ));
        }
    }
    None
}

fn fit_aspect_size(tex: &TextureHandle, max_w: f32, max_h: f32) -> egui::Vec2 {
    let nat = tex.size_vec2();
    if nat.x <= 1.0 || nat.y <= 1.0 {
        return egui::vec2(max_w, max_h);
    }
    let scale = (max_w / nat.x).min(max_h / nat.y);
    egui::vec2((nat.x * scale).round(), (nat.y * scale).round())
}

pub fn render_breed_photo_card(
    ui: &mut Ui,
    cache: &mut PortraitCache,
    breed_id: &str,
    is_puppy: bool,
    max_w: f32,
    max_h: f32,
    caption: Option<&str>,
) {
    let dark = ui.visuals().dark_mode;
    let (pup_tex, adu_tex) = cache
        .entry(breed_id.to_string())
        .or_insert_with(|| {
            let ctx = ui.ctx();
            (
                load_breed_texture(ctx, breed_id, "puppy"),
                load_breed_texture(ctx, breed_id, "adult"),
            )
        })
        .clone();
    let tex_opt = if is_puppy { pup_tex } else { adu_tex };
    if let Some(tex) = tex_opt {
        let sz = fit_aspect_size(&tex, max_w, max_h);
        card_frame(ui, dark).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.add(egui::Image::new((tex.id(), tex.size_vec2())).fit_to_exact_size(sz));
                if let Some(cap) = caption {
                    ui.label(RichText::new(cap).small().weak());
                }
            });
        });
    } else {
        draw_breed_portrait(ui, dark, breed_id, is_puppy);
    }
}

pub fn render_photo_banner(
    ui: &mut Ui,
    cache: &mut PortraitCache,
    items: &[(&str, bool, &str)],
    max_w: f32,
    max_h: f32,
) {
    ui.horizontal_wrapped(|ui| {
        for (idx, (breed_id, is_puppy, caption)) in items.iter().enumerate() {
            if idx > 0 {
                ui.add_space(10.0);
            }
            render_breed_photo_card(ui, cache, breed_id, *is_puppy, max_w, max_h, Some(caption));
        }
    });
    ui.add_space(6.0);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncyclopediaTab {
    Detail,
    Compare,
    CuddlyTrap,
}

pub struct AdvisorState {
    pub profile: MatchProfile,
    pub breed_query: String,
    pub media_query: String,
    pub selected_breed_id: String,
    pub enc_tab: EncyclopediaTab,
    pub compare_a: String,
    pub compare_b: String,
    pub show_rescue_tab: bool,
    pub portrait_cache: PortraitCache,
}

impl Default for AdvisorState {
    fn default() -> Self {
        Self {
            profile: MatchProfile::preset("family_kids_cat"),
            breed_query: String::new(),
            media_query: String::new(),
            selected_breed_id: "golden-retriever".into(),
            enc_tab: EncyclopediaTab::Detail,
            compare_a: "golden-retriever".into(),
            compare_b: "cavalier-king-charles".into(),
            show_rescue_tab: false,
            portrait_cache: HashMap::new(),
        }
    }
}

pub fn ui_matcher(ui: &mut Ui, st: &mut AdvisorState) {
    let dark = ui.visuals().dark_mode;
    let pal = palette(dark);
    hero_header(
        ui,
        dark,
        "Welcher Hund passt zu dir?",
        "Familien-, Wohnort- & Alltagsmatching (von Einsamer Oldie bis Almöhi)",
    );

    ui.horizontal_wrapped(|ui| {
        if ui.button("Einsamer Oldie").clicked() {
            st.profile = MatchProfile::preset("oldie");
        }
        if ui.button("Familie mit 3 Kids & Katze").clicked() {
            st.profile = MatchProfile::preset("family_kids_cat");
        }
        if ui.button("Almöhi / Bergbauer").clicked() {
            st.profile = MatchProfile::preset("almoehi");
        }
        if ui.button("Innenstadt-Single").clicked() {
            st.profile = MatchProfile::preset("city_single");
        }
        if ui.button("Sportler / Outdoor").clicked() {
            st.profile = MatchProfile::preset("sporty");
        }
    });

    ui.separator();
    egui::Frame::group(ui.style()).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Wohnort:").strong());
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::CityApartment,
                "Innenstadt-Wohnung",
            );
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::SuburbanHouse,
                "Haus mit Garten",
            );
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::RuralFarmAlmoehi,
                "Almöhi / Alleinlage",
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut st.profile.has_kids, "Kinder im Haushalt");
            if st.profile.has_kids {
                ui.add(egui::Slider::new(&mut st.profile.kids_count, 1..=5).text("Anzahl Kids"));
            }
            ui.checkbox(&mut st.profile.has_cats, "Katze(n) vorhanden");
            ui.checkbox(&mut st.profile.is_senior_owner, "Senior / Oldie");
            ui.checkbox(&mut st.profile.first_time_owner, "Ersthundebesitzer");
        });

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut st.profile.has_elevator_or_ground, "Lift / Erdgeschoss");
            ui.checkbox(
                &mut st.profile.quiet_neighbor_needed,
                "Ruhige Nachbarn nötig",
            );
            ui.checkbox(
                &mut st.profile.low_shedding_preferred,
                "Wenig Haaren / Allergiker",
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::Slider::new(&mut st.profile.daily_exercise_min, 20..=180)
                    .text("Min. Auslauf/Tag"),
            );
            ui.add(
                egui::Slider::new(&mut st.profile.alone_hours_day, 0.0..=8.0)
                    .text("Std. allein/Tag"),
            );
            ui.label("Max Größe:");
            ui.selectable_value(&mut st.profile.max_size, DogSize::Small, "Klein");
            ui.selectable_value(&mut st.profile.max_size, DogSize::Medium, "Mittel");
            ui.selectable_value(&mut st.profile.max_size, DogSize::Large, "Groß");
            ui.selectable_value(&mut st.profile.max_size, DogSize::Giant, "Riese");
        });
    });

    ui.add_space(6.0);
    let results = match_breeds(&st.profile);
    ScrollArea::vertical().show(ui, |ui| {
        for r in results.iter().take(12) {
            let score_color = if r.score >= 80 {
                pal.good
            } else if r.score >= 60 {
                pal.warn
            } else {
                pal.danger
            };
            card_frame(ui, dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    render_breed_photo_card(
                        ui,
                        &mut st.portrait_cache,
                        &r.breed.id,
                        false,
                        185.0,
                        138.0,
                        None,
                    );
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(
                                ui,
                                &format!("{}% Match", r.score),
                                score_color,
                                Color32::WHITE,
                            );
                            ui.label(
                                RichText::new(&r.breed.name_de)
                                    .strong()
                                    .size(16.0)
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "({}, {}-{} kg, ~{} EUR/Monat)",
                                    r.breed.size.label_de(),
                                    r.breed.weight_kg_min,
                                    r.breed.weight_kg_max,
                                    r.breed.monthly_cost_eur
                                ))
                                .color(pal.text_muted),
                            );
                        });
                        ui.add_space(3.0);
                        ui.label(&r.breed.temperament);
                        for p in &r.pros {
                            ui.colored_label(pal.good, format!("+ {p}"));
                        }
                        for w in &r.warnings {
                            ui.colored_label(pal.warn, format!("! {w}"));
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    });
}

pub fn ui_encyclopedia(ui: &mut Ui, st: &mut AdvisorState) {
    let dark = ui.visuals().dark_mode;
    let pal = palette(dark);
    ui.heading("Hundeenzyklopädie (30 Rassen, Vergleich & Teddybär-Falle)");
    ui.horizontal_wrapped(|ui| {
        ui.label("Suche:");
        ui.text_edit_singleline(&mut st.breed_query);
        ui.selectable_value(&mut st.enc_tab, EncyclopediaTab::Detail, "Detailansicht");
        ui.selectable_value(
            &mut st.enc_tab,
            EncyclopediaTab::Compare,
            "Rasse-Vergleich (A vs. B)",
        );
        ui.selectable_value(
            &mut st.enc_tab,
            EncyclopediaTab::CuddlyTrap,
            "Teddybär-Falle (Chow-Chow & Co.)",
        );
    });

    if st.enc_tab == EncyclopediaTab::CuddlyTrap {
        ui.separator();
        card_frame(ui, dark).show(ui, |ui| {
            ui.colored_label(
                pal.warn,
                RichText::new("Achtung Teddybär-Falle: Rassen, die kuschelig aussehen, es aber NICHT sind!")
                    .strong()
                    .size(15.5),
            );
            ui.label("Flauschiges Fell und niedliche Gesichter täuschen Anfänger oft: Rassen wie der Chow-Chow, Akita, Shar-Pei oder Corgi wirken wie Plüschtiere, sind im Wesen aber distanziert, territorial oder anspruchsvolle Arbeitshunde.");
        });
        ui.add_space(6.0);
        ScrollArea::vertical().show(ui, |ui| {
            for trap in cuddly_trap_breeds() {
                card_frame(ui, dark).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        render_breed_photo_card(
                            ui,
                            &mut st.portrait_cache,
                            &trap.photo_breed_id,
                            false,
                            210.0,
                            155.0,
                            None,
                        );
                        ui.add_space(12.0);
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(&trap.breed_name)
                                    .strong()
                                    .size(16.5)
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(format!("Optik-Täuschung: {}", trap.looks_like))
                                    .color(pal.accent),
                            );
                            ui.add_space(3.0);
                            ui.colored_label(pal.warn, format!("Realität: {}", trap.reality));
                        });
                    });
                });
                ui.add_space(5.0);
            }
        });
        return;
    }

    let breeds = all_breeds();
    if st.enc_tab == EncyclopediaTab::Compare {
        ui.separator();
        ui.horizontal(|ui| {
            egui::ComboBox::from_label("Rasse A")
                .selected_text(
                    breeds
                        .iter()
                        .find(|b| b.id == st.compare_a)
                        .map_or("Wählen", |b| b.name_de.as_str()),
                )
                .show_ui(ui, |ui| {
                    for b in &breeds {
                        ui.selectable_value(&mut st.compare_a, b.id.clone(), &b.name_de);
                    }
                });
            egui::ComboBox::from_label("Rasse B")
                .selected_text(
                    breeds
                        .iter()
                        .find(|b| b.id == st.compare_b)
                        .map_or("Wählen", |b| b.name_de.as_str()),
                )
                .show_ui(ui, |ui| {
                    for b in &breeds {
                        ui.selectable_value(&mut st.compare_b, b.id.clone(), &b.name_de);
                    }
                });
        });
        if let (Some(a), Some(b)) = (
            breeds.iter().find(|x| x.id == st.compare_a),
            breeds.iter().find(|x| x.id == st.compare_b),
        ) {
            ui.add_space(6.0);
            egui::Grid::new("cmp_grid")
                .striped(true)
                .num_columns(3)
                .show(ui, |ui| {
                    ui.label(RichText::new("Merkmal").strong());
                    ui.label(RichText::new(&a.name_de).strong());
                    ui.label(RichText::new(&b.name_de).strong());
                    ui.end_row();

                    let rows: [(&str, String, String); 10] = [
                        ("Größe", a.size.label_de().into(), b.size.label_de().into()),
                        (
                            "Gewicht",
                            format!("{}-{} kg", a.weight_kg_min, a.weight_kg_max),
                            format!("{}-{} kg", b.weight_kg_min, b.weight_kg_max),
                        ),
                        (
                            "Auslauf/Tag",
                            format!("{} Min", a.exercise_minutes_day),
                            format!("{} Min", b.exercise_minutes_day),
                        ),
                        (
                            "Kosten/Monat",
                            format!("~{} EUR", a.monthly_cost_eur),
                            format!("~{} EUR", b.monthly_cost_eur),
                        ),
                        (
                            "Energie",
                            format!("{}/5", a.energy),
                            format!("{}/5", b.energy),
                        ),
                        (
                            "Anfänger-Schwierigkeit",
                            format!("{}/5", a.beginner_difficulty),
                            format!("{}/5", b.beginner_difficulty),
                        ),
                        (
                            "Kinderfreundlich",
                            format!("{}/5", a.kid_friendly),
                            format!("{}/5", b.kid_friendly),
                        ),
                        (
                            "Katzenverträglich",
                            format!("{}/5", a.cat_friendly),
                            format!("{}/5", b.cat_friendly),
                        ),
                        (
                            "Wohnungs-Eignung",
                            format!("{}/5", a.apartment_fit),
                            format!("{}/5", b.apartment_fit),
                        ),
                        (
                            "Bellneigung",
                            format!("{}/5", a.barking),
                            format!("{}/5", b.barking),
                        ),
                    ];
                    for (lbl, va, vb) in rows {
                        ui.label(lbl);
                        ui.label(va);
                        ui.label(vb);
                        ui.end_row();
                    }
                });
        }
        return;
    }
    let q = st.breed_query.trim().to_lowercase();
    let filtered: Vec<&Breed> = breeds
        .iter()
        .filter(|b| {
            q.is_empty()
                || b.name_de.to_lowercase().contains(&q)
                || b.temperament.to_lowercase().contains(&q)
                || b.ideal_for.to_lowercase().contains(&q)
        })
        .collect();

    egui::Panel::left("enc_breed_list")
        .resizable(true)
        .default_size(260.0)
        .min_size(170.0)
        .max_size(480.0)
        .show(ui, |ui| {
            ScrollArea::vertical().id_salt("enc_list").show(ui, |ui| {
                for b in &filtered {
                    let sel = st.selected_breed_id == b.id;
                    if ui
                        .selectable_label(sel, format!("{} ({})", b.name_de, b.size.label_de()))
                        .clicked()
                    {
                        st.selected_breed_id = b.id.clone();
                    }
                }
            });
        });

    egui::CentralPanel::default()
        .frame(egui::Frame::NONE)
        .show(ui, |ui| {
            ScrollArea::vertical().id_salt("enc_detail").show(ui, |ui| {
                let dark = ui.visuals().dark_mode;
                let pal = palette(dark);
                if let Some(b) = breeds.iter().find(|x| x.id == st.selected_breed_id) {
                    card_frame(ui, dark).show(ui, |ui| {
                        ui.heading(&b.name_de);
                        ui.label(
                            RichText::new(format!(
                                "{} | Herkunft: {} | Lebenserwartung: {} Jahre",
                                b.fci_group, b.origin, b.lifespan_years
                            ))
                            .color(pal.text_muted),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            render_breed_photo_card(
                                ui,
                                &mut st.portrait_cache,
                                &b.id,
                                true,
                                280.0,
                                210.0,
                                Some("Welpe"),
                            );
                            ui.add_space(12.0);
                            render_breed_photo_card(
                                ui,
                                &mut st.portrait_cache,
                                &b.id,
                                false,
                                280.0,
                                210.0,
                                Some("Erwachsen"),
                            );
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            pill_badge(
                                ui,
                                &format!("{}-{} kg", b.weight_kg_min, b.weight_kg_max),
                                pal.accent_soft,
                                pal.accent,
                            );
                            pill_badge(
                                ui,
                                &format!("{} Min Auslauf/Tag", b.exercise_minutes_day),
                                pal.bg_card_alt,
                                pal.text_primary,
                            );
                            pill_badge(
                                ui,
                                &format!("~{} EUR/Monat", b.monthly_cost_eur),
                                pal.bg_card_alt,
                                pal.text_primary,
                            );
                        });
                        ui.separator();
                        stat_bar(ui, dark, "Energie", b.energy, 5, pal.accent);
                        stat_bar(
                            ui,
                            dark,
                            "Anfänger-Anspruch",
                            b.beginner_difficulty,
                            5,
                            pal.warn,
                        );
                        stat_bar(ui, dark, "Kinderfreundlich", b.kid_friendly, 5, pal.good);
                        stat_bar(ui, dark, "Katzenverträglich", b.cat_friendly, 5, pal.good);
                        stat_bar(ui, dark, "Wohnungs-Eignung", b.apartment_fit, 5, pal.accent);
                        stat_bar(ui, dark, "Alm/Land-Eignung", b.rural_fit, 5, pal.good);
                        stat_bar(ui, dark, "Bellneigung", b.barking, 5, pal.warn);
                        stat_bar(ui, dark, "Haaren", b.shedding, 5, pal.warn);
                        ui.separator();
                        ui.label(RichText::new("Wesen:").strong());
                        ui.label(&b.temperament);
                        ui.label(RichText::new("Ideal für:").strong());
                        ui.label(&b.ideal_for);
                        ui.label(RichText::new("Gesundheit & Vorsorge:").strong());
                        ui.label(&b.health_notes);
                        ui.colored_label(pal.warn, format!("Achtung: {}", b.watch_out));
                    });
                }
            });
        });
}

pub fn ui_breeders_and_rescue(ui: &mut Ui, st: &mut AdvisorState) {
    ui.heading("Züchterübersicht & Rettungshunde (Woher nehmen?)");
    render_photo_banner(
        ui,
        &mut st.portrait_cache,
        &[
            ("golden-retriever", true, "Seriöse Welpenaufzucht"),
            ("mischling-tierheim", false, "Tierheim- & Rettungshunde"),
            ("berner-sennenhund", true, "Gesundheitsgeprüfte Elterntiere"),
        ],
        240.0,
        175.0,
    );
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut st.show_rescue_tab,
            false,
            "Seriöse Züchter & Red Flags",
        );
        ui.selectable_value(
            &mut st.show_rescue_tab,
            true,
            "Rettungshunde, Tierheime & Auslandstierschutz",
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        if !st.show_rescue_tab {
            ui.label(
                RichText::new("Seriöse Zuchtverbände (DACH)")
                    .strong()
                    .size(15.0),
            );
            for br in breeders() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(RichText::new(&br.name).strong());
                    ui.label(format!(
                        "Region: {} | Verband: {}",
                        br.region, br.association
                    ));
                    ui.label(format!("Rassen: {}", br.breeds));
                    ui.label(format!("Gesundheitschecks: {}", br.health_checks));
                    ui.label(RichText::new(&br.website).weak());
                    ui.label(&br.notes);
                });
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("WARNUNG: Woran du unseriöse Welpenhändler erkennst (Red Flags)")
                    .strong()
                    .color(Color32::from_rgb(220, 80, 80)),
            );
            for rf in breeder_red_flags() {
                ui.label(format!("• {rf}"));
            }
        } else {
            ui.label(
                RichText::new("Tierheime & Rettungshunde-Organisationen")
                    .strong()
                    .size(15.0),
            );
            for org in rescue_orgs() {
                egui::Frame::group(ui.style()).show(ui, |ui| {
                    ui.label(RichText::new(&org.name).strong());
                    ui.label(format!("Region: {} | Fokus: {}", org.region, org.focus));
                    ui.label(RichText::new(&org.website).weak());
                    ui.label(&org.notes);
                });
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new("Checkliste Auslandstierschutz & Mittelmeerkrankheiten")
                    .strong()
                    .color(Color32::from_rgb(220, 160, 60)),
            );
            for item in rescue_foreign_checklist() {
                ui.label(format!("• {item}"));
            }
        }
    });
}

pub fn ui_dogs_in_media(ui: &mut Ui, st: &mut AdvisorState) {
    let dark = ui.visuals().dark_mode;
    let pal = palette(dark);
    hero_header(
        ui,
        dark,
        "Hunde in Medien, Film & Popkultur",
        "Von Rin Tin Tin über Lassie bis Kommissar Rex -- und der wichtige Realitäts-Check",
    );

    card_frame(ui, dark).show(ui, |ui| {
        ui.colored_label(
            pal.warn,
            RichText::new("Der 'Lassie- & 101-Dalmatiner-Effekt': Filmhunde sind Profis!")
                .strong(),
        );
        ui.label("Nach großen Kinofilmen und TV-Serien explodieren oft die Welpenkäufe genau dieser Rasse -- und Monate später landen überforderte Junghunde im Tierheim. Lass dich inspirieren, aber wähle deine Rasse immer nach deinem echten Alltag!");
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.label("Suche:");
        ui.text_edit_singleline(&mut st.media_query);
    });
    ui.separator();

    let q = st.media_query.trim().to_lowercase();
    ScrollArea::vertical().show(ui, |ui| {
        for dog in media_dogs() {
            if !q.is_empty()
                && !dog.name.to_lowercase().contains(&q)
                && !dog.breed_label.to_lowercase().contains(&q)
                && !dog.story.to_lowercase().contains(&q)
            {
                continue;
            }
            card_frame(ui, dark).show(ui, |ui| {
                ui.horizontal(|ui| {
                    render_breed_photo_card(
                        ui,
                        &mut st.portrait_cache,
                        &dog.photo_breed_id,
                        false,
                        250.0,
                        185.0,
                        Some(&dog.breed_label),
                    );
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(&dog.name)
                                .strong()
                                .size(17.5)
                                .color(pal.text_primary),
                        );
                        ui.label(RichText::new(&dog.era_and_medium).color(pal.accent));
                        ui.add_space(4.0);
                        ui.label(&dog.story);
                        ui.add_space(4.0);
                        ui.colored_label(
                            pal.warn,
                            format!("Realitäts-Check: {}", dog.reality_check),
                        );
                    });
                });
            });
            ui.add_space(6.0);
        }
    });
}
