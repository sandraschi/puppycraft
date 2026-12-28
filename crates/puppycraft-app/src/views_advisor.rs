use crate::i18n::{t, tf};
use crate::theme::{
    draw_breed_portrait, hero_header, on_badge, palette_from_skin, pill_badge, stat_bar,
};
use craft_biz_ui::skins::{self, SkinPalette};
use egui::{ColorImage, RichText, ScrollArea, TextureHandle, TextureOptions, Ui};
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

#[allow(clippy::too_many_arguments)]
pub fn render_breed_photo_card(
    ui: &mut Ui,
    skin_pal: &SkinPalette,
    cache: &mut PortraitCache,
    breed_id: &str,
    is_puppy: bool,
    max_w: f32,
    max_h: f32,
    caption: Option<&str>,
) {
    let pal = palette_from_skin(skin_pal);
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
        skins::skin_card(ui, skin_pal, |ui| {
            ui.vertical(|ui| {
                ui.add(egui::Image::new((tex.id(), tex.size_vec2())).fit_to_exact_size(sz));
                if let Some(cap) = caption {
                    ui.label(RichText::new(t(cap)).small().color(pal.text_muted));
                }
            });
        });
    } else {
        draw_breed_portrait(ui, skin_pal, breed_id, is_puppy);
    }
}

pub fn render_photo_banner(
    ui: &mut Ui,
    skin_pal: &SkinPalette,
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
            render_breed_photo_card(
                ui,
                skin_pal,
                cache,
                breed_id,
                *is_puppy,
                max_w,
                max_h,
                Some(caption),
            );
        }
    });
    ui.add_space(6.0);
}

fn translate_match_warning(w: &str, br: &Breed) -> String {
    if w.starts_with("Größer als gewünscht") {
        tf(
            "Größer als gewünscht ({size})",
            &[("size", &t(br.size.label_de()))],
        )
    } else if w.starts_with("Braucht ca.") && w.contains("Min/Tag Auslauf") {
        tf(
            "Braucht ca. {min} Min/Tag Auslauf (mehr als angegeben)",
            &[("min", &br.exercise_minutes_day.to_string())],
        )
    } else {
        t(w)
    }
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

pub fn ui_matcher(ui: &mut Ui, st: &mut AdvisorState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Welcher Hund passt zu dir?"),
        &t("Familien-, Wohnort- & Alltagsmatching (von Einsamer Oldie bis Almöhi)"),
    );

    ui.horizontal_wrapped(|ui| {
        if ui.button(t("Einsamer Oldie")).clicked() {
            st.profile = MatchProfile::preset("oldie");
        }
        if ui.button(t("Familie mit 3 Kids & Katze")).clicked() {
            st.profile = MatchProfile::preset("family_kids_cat");
        }
        if ui.button(t("Almöhi / Bergbauer")).clicked() {
            st.profile = MatchProfile::preset("almoehi");
        }
        if ui.button(t("Innenstadt-Single")).clicked() {
            st.profile = MatchProfile::preset("city_single");
        }
        if ui.button(t("Sportler / Outdoor")).clicked() {
            st.profile = MatchProfile::preset("sporty");
        }
    });

    ui.separator();
    skins::skin_card(ui, skin_pal, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("Wohnort:")).strong());
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::CityApartment,
                t("Innenstadt-Wohnung"),
            );
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::SuburbanHouse,
                t("Haus mit Garten"),
            );
            ui.selectable_value(
                &mut st.profile.living,
                LivingType::RuralFarmAlmoehi,
                t("Almöhi / Alleinlage"),
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut st.profile.has_kids, t("Kinder im Haushalt"));
            if st.profile.has_kids {
                ui.add(egui::Slider::new(&mut st.profile.kids_count, 1..=5).text(t("Anzahl Kids")));
            }
            ui.checkbox(&mut st.profile.has_cats, t("Katze(n) vorhanden"));
            ui.checkbox(&mut st.profile.is_senior_owner, t("Senior / Oldie"));
            ui.checkbox(&mut st.profile.first_time_owner, t("Ersthundebesitzer"));
        });

        ui.horizontal_wrapped(|ui| {
            ui.checkbox(
                &mut st.profile.has_elevator_or_ground,
                t("Lift / Erdgeschoss"),
            );
            ui.checkbox(
                &mut st.profile.quiet_neighbor_needed,
                t("Ruhige Nachbarn nötig"),
            );
            ui.checkbox(
                &mut st.profile.low_shedding_preferred,
                t("Wenig Haaren / Allergiker"),
            );
        });

        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::Slider::new(&mut st.profile.daily_exercise_min, 20..=180)
                    .text(t("Min. Auslauf/Tag")),
            );
            ui.add(
                egui::Slider::new(&mut st.profile.alone_hours_day, 0.0..=8.0)
                    .text(t("Std. allein/Tag")),
            );
            ui.label(t("Max Größe:"));
            ui.selectable_value(&mut st.profile.max_size, DogSize::Small, t("Klein"));
            ui.selectable_value(&mut st.profile.max_size, DogSize::Medium, t("Mittel"));
            ui.selectable_value(&mut st.profile.max_size, DogSize::Large, t("Groß"));
            ui.selectable_value(&mut st.profile.max_size, DogSize::Giant, t("Riese"));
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
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    render_breed_photo_card(
                        ui,
                        skin_pal,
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
                            skins::status_led(ui, score_color);
                            pill_badge(
                                ui,
                                &tf("{score}% Match", &[("score", &r.score.to_string())]),
                                score_color,
                                on_badge(score_color),
                            );
                            ui.label(
                                RichText::new(t(&r.breed.name_de))
                                    .strong()
                                    .size(16.0)
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(tf(
                                    "({size}, {min}-{max} kg, ~{eur} EUR/Monat)",
                                    &[
                                        ("size", &t(r.breed.size.label_de())),
                                        ("min", &r.breed.weight_kg_min.to_string()),
                                        ("max", &r.breed.weight_kg_max.to_string()),
                                        ("eur", &r.breed.monthly_cost_eur.to_string()),
                                    ],
                                ))
                                .color(pal.text_muted),
                            );
                        });
                        ui.add_space(3.0);
                        ui.label(t(&r.breed.temperament));
                        for p in &r.pros {
                            ui.colored_label(pal.good, format!("+ {}", t(p)));
                        }
                        for w in &r.warnings {
                            ui.colored_label(
                                pal.warn,
                                format!("! {}", translate_match_warning(w, &r.breed)),
                            );
                        }
                    });
                });
            });
            ui.add_space(4.0);
        }
    });
}

pub fn ui_encyclopedia(ui: &mut Ui, st: &mut AdvisorState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t(
        "Hundeenzyklopädie (30 Rassen, Vergleich & Teddybär-Falle)",
    ));
    ui.horizontal_wrapped(|ui| {
        ui.label(t("Suche:"));
        ui.text_edit_singleline(&mut st.breed_query);
        ui.selectable_value(&mut st.enc_tab, EncyclopediaTab::Detail, t("Detailansicht"));
        ui.selectable_value(
            &mut st.enc_tab,
            EncyclopediaTab::Compare,
            t("Rasse-Vergleich (A vs. B)"),
        );
        ui.selectable_value(
            &mut st.enc_tab,
            EncyclopediaTab::CuddlyTrap,
            t("Teddybär-Falle (Chow-Chow & Co.)"),
        );
    });

    if st.enc_tab == EncyclopediaTab::CuddlyTrap {
        ui.separator();
        skins::skin_card(ui, skin_pal, |ui| {
            ui.colored_label(
                pal.warn,
                RichText::new(t(
                    "Achtung Teddybär-Falle: Rassen, die kuschelig aussehen, es aber NICHT sind!",
                ))
                .strong()
                .size(15.5),
            );
            ui.label(t("Flauschiges Fell und niedliche Gesichter täuschen Anfänger oft: Rassen wie der Chow-Chow, Akita, Shar-Pei oder Corgi wirken wie Plüschtiere, sind im Wesen aber distanziert, territorial oder anspruchsvolle Arbeitshunde."));
        });
        ui.add_space(6.0);
        ScrollArea::vertical().show(ui, |ui| {
            for trap in cuddly_trap_breeds() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal(|ui| {
                        render_breed_photo_card(
                            ui,
                            skin_pal,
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
                                RichText::new(t(&trap.breed_name))
                                    .strong()
                                    .size(16.5)
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(tf(
                                    "Optik-Täuschung: {text}",
                                    &[("text", &t(&trap.looks_like))],
                                ))
                                .color(pal.accent),
                            );
                            ui.add_space(3.0);
                            ui.colored_label(
                                pal.warn,
                                tf("Realität: {text}", &[("text", &t(&trap.reality))]),
                            );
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
            let label_a = breeds
                .iter()
                .find(|b| b.id == st.compare_a)
                .map(|b| t(&b.name_de))
                .unwrap_or_else(|| t("Wählen"));
            egui::ComboBox::from_label(t("Rasse A"))
                .selected_text(label_a)
                .show_ui(ui, |ui| {
                    for b in &breeds {
                        ui.selectable_value(&mut st.compare_a, b.id.clone(), t(&b.name_de));
                    }
                });
            let label_b = breeds
                .iter()
                .find(|b| b.id == st.compare_b)
                .map(|b| t(&b.name_de))
                .unwrap_or_else(|| t("Wählen"));
            egui::ComboBox::from_label(t("Rasse B"))
                .selected_text(label_b)
                .show_ui(ui, |ui| {
                    for b in &breeds {
                        ui.selectable_value(&mut st.compare_b, b.id.clone(), t(&b.name_de));
                    }
                });
        });
        if let (Some(a), Some(b)) = (
            breeds.iter().find(|x| x.id == st.compare_a),
            breeds.iter().find(|x| x.id == st.compare_b),
        ) {
            ui.add_space(6.0);
            skins::skin_card(ui, skin_pal, |ui| {
                egui::Grid::new("cmp_grid")
                    .striped(true)
                    .num_columns(3)
                    .show(ui, |ui| {
                        ui.label(RichText::new(t("Merkmal")).strong());
                        ui.label(RichText::new(t(&a.name_de)).strong());
                        ui.label(RichText::new(t(&b.name_de)).strong());
                        ui.end_row();

                        let rows: [(String, String, String); 10] = [
                            (t("Größe"), t(a.size.label_de()), t(b.size.label_de())),
                            (
                                t("Gewicht"),
                                format!("{}-{} kg", a.weight_kg_min, a.weight_kg_max),
                                format!("{}-{} kg", b.weight_kg_min, b.weight_kg_max),
                            ),
                            (
                                t("Auslauf/Tag"),
                                tf("{min} Min", &[("min", &a.exercise_minutes_day.to_string())]),
                                tf("{min} Min", &[("min", &b.exercise_minutes_day.to_string())]),
                            ),
                            (
                                t("Kosten/Monat"),
                                format!("~{} EUR", a.monthly_cost_eur),
                                format!("~{} EUR", b.monthly_cost_eur),
                            ),
                            (
                                t("Energie"),
                                format!("{}/5", a.energy),
                                format!("{}/5", b.energy),
                            ),
                            (
                                t("Anfänger-Schwierigkeit"),
                                format!("{}/5", a.beginner_difficulty),
                                format!("{}/5", b.beginner_difficulty),
                            ),
                            (
                                t("Kinderfreundlich"),
                                format!("{}/5", a.kid_friendly),
                                format!("{}/5", b.kid_friendly),
                            ),
                            (
                                t("Katzenverträglich"),
                                format!("{}/5", a.cat_friendly),
                                format!("{}/5", b.cat_friendly),
                            ),
                            (
                                t("Wohnungs-Eignung"),
                                format!("{}/5", a.apartment_fit),
                                format!("{}/5", b.apartment_fit),
                            ),
                            (
                                t("Bellneigung"),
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
                || b.name_en.to_lowercase().contains(&q)
                || t(&b.name_de).to_lowercase().contains(&q)
                || b.temperament.to_lowercase().contains(&q)
                || t(&b.temperament).to_lowercase().contains(&q)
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
                        .selectable_label(
                            sel,
                            format!("{} ({})", t(&b.name_de), t(b.size.label_de())),
                        )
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
                if let Some(b) = breeds.iter().find(|x| x.id == st.selected_breed_id) {
                    skins::skin_card(ui, skin_pal, |ui| {
                        ui.heading(t(&b.name_de));
                        ui.label(
                            RichText::new(tf(
                                "{fci} | Herkunft: {origin} | Lebenserwartung: {life} Jahre",
                                &[
                                    ("fci", &t(&b.fci_group)),
                                    ("origin", &t(&b.origin)),
                                    ("life", &b.lifespan_years),
                                ],
                            ))
                            .color(pal.text_muted),
                        );
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            render_breed_photo_card(
                                ui,
                                skin_pal,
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
                                skin_pal,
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
                                &tf(
                                    "{min} Min Auslauf/Tag",
                                    &[("min", &b.exercise_minutes_day.to_string())],
                                ),
                                pal.bg_card_alt,
                                pal.text_primary,
                            );
                            pill_badge(
                                ui,
                                &tf(
                                    "~{eur} EUR/Monat",
                                    &[("eur", &b.monthly_cost_eur.to_string())],
                                ),
                                pal.bg_card_alt,
                                pal.text_primary,
                            );
                        });
                        ui.separator();
                        stat_bar(ui, skin_pal, &t("Energie"), b.energy, 5, pal.accent);
                        stat_bar(
                            ui,
                            skin_pal,
                            &t("Anfänger-Anspruch"),
                            b.beginner_difficulty,
                            5,
                            pal.warn,
                        );
                        stat_bar(
                            ui,
                            skin_pal,
                            &t("Kinderfreundlich"),
                            b.kid_friendly,
                            5,
                            pal.good,
                        );
                        stat_bar(
                            ui,
                            skin_pal,
                            &t("Katzenverträglich"),
                            b.cat_friendly,
                            5,
                            pal.good,
                        );
                        stat_bar(
                            ui,
                            skin_pal,
                            &t("Wohnungs-Eignung"),
                            b.apartment_fit,
                            5,
                            pal.accent,
                        );
                        stat_bar(
                            ui,
                            skin_pal,
                            &t("Alm/Land-Eignung"),
                            b.rural_fit,
                            5,
                            pal.good,
                        );
                        stat_bar(ui, skin_pal, &t("Bellneigung"), b.barking, 5, pal.warn);
                        stat_bar(ui, skin_pal, &t("Haaren"), b.shedding, 5, pal.warn);
                        ui.separator();
                        ui.label(RichText::new(t("Wesen:")).strong());
                        ui.label(t(&b.temperament));
                        ui.label(RichText::new(t("Ideal für:")).strong());
                        ui.label(t(&b.ideal_for));
                        ui.label(RichText::new(t("Gesundheit & Vorsorge:")).strong());
                        ui.label(t(&b.health_notes));
                        ui.colored_label(
                            pal.warn,
                            tf("Achtung: {text}", &[("text", &t(&b.watch_out))]),
                        );
                    });
                }
            });
        });
}

pub fn ui_breeders_and_rescue(ui: &mut Ui, st: &mut AdvisorState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Züchterübersicht & Rettungshunde (Woher nehmen?)"));
    render_photo_banner(
        ui,
        skin_pal,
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
            t("Seriöse Züchter & Red Flags"),
        );
        ui.selectable_value(
            &mut st.show_rescue_tab,
            true,
            t("Rettungshunde, Tierheime & Auslandstierschutz"),
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        if !st.show_rescue_tab {
            ui.label(
                RichText::new(t("Seriöse Zuchtverbände (DACH)"))
                    .strong()
                    .size(15.0),
            );
            for br in breeders() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(&br.name)).strong());
                    ui.label(tf(
                        "Region: {region} | Verband: {assoc}",
                        &[("region", &t(&br.region)), ("assoc", &t(&br.association))],
                    ));
                    ui.label(tf("Rassen: {breeds}", &[("breeds", &t(&br.breeds))]));
                    ui.label(tf(
                        "Gesundheitschecks: {checks}",
                        &[("checks", &t(&br.health_checks))],
                    ));
                    ui.label(RichText::new(&br.website).color(pal.text_muted));
                    ui.label(t(&br.notes));
                });
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(
                    RichText::new(t(
                        "WARNUNG: Woran du unseriöse Welpenhändler erkennst (Red Flags)",
                    ))
                    .strong()
                    .color(pal.danger),
                );
                for rf in breeder_red_flags() {
                    ui.label(format!("- {}", t(rf)));
                }
            });
        } else {
            ui.label(
                RichText::new(t("Tierheime & Rettungshunde-Organisationen"))
                    .strong()
                    .size(15.0),
            );
            for org in rescue_orgs() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(&org.name)).strong());
                    ui.label(tf(
                        "Region: {region} | Fokus: {focus}",
                        &[("region", &t(&org.region)), ("focus", &t(&org.focus))],
                    ));
                    ui.label(RichText::new(&org.website).color(pal.text_muted));
                    ui.label(t(&org.notes));
                });
                ui.add_space(4.0);
            }
            ui.add_space(8.0);
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(
                    RichText::new(t("Checkliste Auslandstierschutz & Mittelmeerkrankheiten"))
                        .strong()
                        .color(pal.warn),
                );
                for item in rescue_foreign_checklist() {
                    ui.label(format!("- {}", t(item)));
                }
            });
        }
    });
}

pub fn ui_dogs_in_media(ui: &mut Ui, st: &mut AdvisorState, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Hunde in Medien, Film & Popkultur"),
        &t("Von Rin Tin Tin über Lassie bis Kommissar Rex -- und der wichtige Realitäts-Check"),
    );

    skins::skin_card(ui, skin_pal, |ui| {
        ui.colored_label(
            pal.warn,
            RichText::new(t(
                "Der 'Lassie- & 101-Dalmatiner-Effekt': Filmhunde sind Profis!",
            ))
            .strong(),
        );
        ui.label(t("Nach großen Kinofilmen und TV-Serien explodieren oft die Welpenkäufe genau dieser Rasse -- und Monate später landen überforderte Junghunde im Tierheim. Lass dich inspirieren, aber wähle deine Rasse immer nach deinem echten Alltag!"));
    });
    ui.add_space(6.0);

    ui.horizontal(|ui| {
        ui.label(t("Suche:"));
        ui.text_edit_singleline(&mut st.media_query);
    });
    ui.separator();

    let q = st.media_query.trim().to_lowercase();
    ScrollArea::vertical().show(ui, |ui| {
        for dog in media_dogs() {
            let name_t = t(&dog.name);
            let breed_t = t(&dog.breed_label);
            let story_t = t(&dog.story);
            if !q.is_empty()
                && !dog.name.to_lowercase().contains(&q)
                && !name_t.to_lowercase().contains(&q)
                && !dog.breed_label.to_lowercase().contains(&q)
                && !breed_t.to_lowercase().contains(&q)
                && !dog.story.to_lowercase().contains(&q)
                && !story_t.to_lowercase().contains(&q)
            {
                continue;
            }
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    render_breed_photo_card(
                        ui,
                        skin_pal,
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
                            RichText::new(name_t)
                                .strong()
                                .size(17.5)
                                .color(pal.text_primary),
                        );
                        ui.label(RichText::new(t(&dog.era_and_medium)).color(pal.accent));
                        ui.add_space(4.0);
                        ui.label(story_t);
                        ui.add_space(4.0);
                        ui.colored_label(
                            pal.warn,
                            tf(
                                "Realitäts-Check: {text}",
                                &[("text", &t(&dog.reality_check))],
                            ),
                        );
                    });
                });
            });
            ui.add_space(6.0);
        }
    });
}
