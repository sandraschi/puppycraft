use crate::i18n::{t, tf};
use crate::theme::{hero_header, on_badge, palette_from_skin, pill_badge};
use crate::views_advisor::{render_breed_photo_card, render_photo_banner, PortraitCache};
use craft_biz_ui::skins::{self, SkinPalette};
use egui::{RichText, ScrollArea, Ui};
use puppycraft_core::knowledge::{
    behavior_problems, insurance_providers, legal_rules, medical_problems, senior_dog_sections,
    trainers, training_deep_dive, training_guides, travel_destinations, travel_packing_list,
    vaccine_schedule_template, vet_clinics, working_dog_roles,
};
use puppycraft_core::store::PuppyStore;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MedicalTab {
    Problems,
    ClinicsAndHospitals,
    Insurance,
}

pub struct CareState {
    pub show_trainers_tab: bool,
    pub show_vaccines_tab: bool,
    pub medical_tab: MedicalTab,
    pub vax_dog: String,
    pub vax_name: String,
    pub vax_given: String,
    pub vax_due: String,
    pub vax_clinic: String,
    pub vax_notes: String,
    pub vax_msg: String,
}

impl Default for CareState {
    fn default() -> Self {
        Self {
            show_trainers_tab: false,
            show_vaccines_tab: false,
            medical_tab: MedicalTab::Problems,
            vax_dog: "Beppo".into(),
            vax_name: "Tollwut Auffrischung".into(),
            vax_given: "2026-11-15".into(),
            vax_due: "2029-11-15".into(),
            vax_clinic: "Tierklinik Wien".into(),
            vax_notes: String::new(),
            vax_msg: String::new(),
        }
    }
}

pub fn ui_training_and_trainers(
    ui: &mut Ui,
    st: &mut CareState,
    cache: &mut PortraitCache,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Welpenerziehung, Hundetrainer & Abrichteplätze"));
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            ("grosspudel", false, "Lernfreudiges Training"),
            ("vizsla", true, "Welpenschule & Sozialisierung"),
            ("border-collie", false, "Kopfarbeit & Rückruf"),
        ],
        235.0,
        170.0,
    );
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut st.show_trainers_tab,
            false,
            t("Welpenerziehung & Phasen"),
        );
        ui.selectable_value(
            &mut st.show_trainers_tab,
            true,
            t("Hundetrainer & Abrichteplätze"),
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        if !st.show_trainers_tab {
            ui.label(
                RichText::new(t(
                    "Grundlagen, Schulen, Einzeltrainer, Methoden & ältere Hunde",
                ))
                .strong()
                .size(16.0)
                .color(pal.accent),
            );
            ui.add_space(4.0);
            for topic in training_deep_dive() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        pill_badge(ui, &t(&topic.category), pal.accent_soft, pal.accent);
                        ui.label(
                            RichText::new(t(&topic.title))
                                .strong()
                                .size(15.5)
                                .color(pal.text_primary),
                        );
                    });
                    ui.label(t(&topic.summary));
                    ui.add_space(3.0);
                    for pt in &topic.key_points {
                        ui.label(format!("- {}", t(pt)));
                    }
                });
                ui.add_space(5.0);
            }
            ui.separator();
            ui.label(
                RichText::new(t("Welpen- & Junghundephasen"))
                    .strong()
                    .size(15.5)
                    .color(pal.accent),
            );
            for g in training_guides() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(
                        RichText::new(format!("{} - {}", t(&g.phase), t(&g.title)))
                            .strong()
                            .size(15.0),
                    );
                    ui.label(t(&g.summary));
                    ui.add_space(4.0);
                    for s in &g.steps {
                        ui.label(format!("- {}", t(s)));
                    }
                    ui.colored_label(
                        pal.warn,
                        tf(
                            "Häufige Fehler: {text}",
                            &[("text", &t(&g.common_mistakes))],
                        ),
                    );
                });
                ui.add_space(4.0);
            }
        } else {
            ui.label(
                RichText::new(t("Seriöse Verbände, Abrichteplätze & Qualitätskriterien"))
                    .strong()
                    .size(15.0),
            );
            for tr in trainers() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(RichText::new(t(&tr.name)).strong());
                    ui.label(tf(
                        "Orte: {city} | Verband: {assoc}",
                        &[("city", &t(&tr.city)), ("assoc", &t(&tr.association))],
                    ));
                    ui.label(tf(
                        "Schwerpunkte: {spec}",
                        &[("spec", &t(&tr.specialties))],
                    ));
                    ui.label(tf(
                        "Methodik: {meth}",
                        &[("meth", &t(&tr.methodology))],
                    ));
                    ui.label(RichText::new(t(&tr.notes)).color(pal.text_muted));
                });
                ui.add_space(4.0);
            }
            ui.add_space(6.0);
            skins::skin_card(ui, skin_pal, |ui| {
                ui.colored_label(
                    pal.danger,
                    t("Finger weg von Trainern mit Stachelhalsband, Leinenruck, Alphawurf oder Wasserflasche!"),
                );
            });
        }
    });
}

pub fn ui_legal_and_vaccines(
    ui: &mut Ui,
    st: &mut CareState,
    store: &Arc<PuppyStore>,
    cache: &mut PortraitCache,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    ui.heading(t("Rechtliches (AT/DE/CH) & Impfungen"));
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            ("dackel", false, "Alltag & Wiener Hundezonen"),
            ("beagle", false, "Haftpflicht, Chip & Impfpass"),
        ],
        235.0,
        170.0,
    );
    ui.horizontal(|ui| {
        ui.selectable_value(&mut st.show_vaccines_tab, false, t("Rechtliches & Gesetze"));
        ui.selectable_value(
            &mut st.show_vaccines_tab,
            true,
            t("Impfungen & Persönlicher Impfpass"),
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        if !st.show_vaccines_tab {
            for r in legal_rules() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.label(
                        RichText::new(format!("{} - {}", t(&r.region), t(&r.topic)))
                            .strong()
                            .size(15.0),
                    );
                    ui.label(RichText::new(t(&r.summary)).italics().color(pal.accent));
                    ui.add_space(3.0);
                    ui.label(t(&r.details));
                });
                ui.add_space(4.0);
            }
        } else {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(RichText::new(t("Standard-Impfschema (WSAVA / StIKo Vet)")).strong());
                for (name, desc, cat) in vaccine_schedule_template() {
                    ui.label(format!("- [{}] {}: {}", t(cat), t(name), t(desc)));
                }
            });
            ui.add_space(6.0);

            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(RichText::new(t("Neue Impfung eintragen")).strong());
                egui::Grid::new("vax_form").num_columns(2).show(ui, |ui| {
                    ui.label(t("Hund:"));
                    ui.text_edit_singleline(&mut st.vax_dog);
                    ui.end_row();
                    ui.label(t("Impfung:"));
                    ui.text_edit_singleline(&mut st.vax_name);
                    ui.end_row();
                    ui.label(t("Datum (YYYY-MM-DD):"));
                    ui.text_edit_singleline(&mut st.vax_given);
                    ui.end_row();
                    ui.label(t("Nächste fällig:"));
                    ui.text_edit_singleline(&mut st.vax_due);
                    ui.end_row();
                    ui.label(t("Tierarzt / Klinik:"));
                    ui.text_edit_singleline(&mut st.vax_clinic);
                    ui.end_row();
                    ui.label(t("Notiz:"));
                    ui.text_edit_singleline(&mut st.vax_notes);
                    ui.end_row();
                });
                if ui.button(t("Impfung speichern")).clicked() {
                    match store.add_vaccination(
                        &st.vax_dog,
                        &st.vax_name,
                        &st.vax_given,
                        &st.vax_due,
                        &st.vax_clinic,
                        &st.vax_notes,
                    ) {
                        Ok(id) => {
                            st.vax_msg = tf("Gespeichert (ID {id})", &[("id", &id.to_string())])
                        }
                        Err(e) => st.vax_msg = tf("Fehler: {err}", &[("err", &e.to_string())]),
                    }
                }
                if !st.vax_msg.is_empty() {
                    ui.label(RichText::new(&st.vax_msg).color(pal.good));
                }
            });

            ui.add_space(6.0);
            ui.label(RichText::new(t("Gespeicherte Impfungen")).strong());
            if let Ok(list) = store.list_vaccinations() {
                for v in list {
                    skins::skin_card(ui, skin_pal, |ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} - {} ({})",
                                v.dog_name, v.vaccine_name, v.vet_clinic
                            ))
                            .strong(),
                        );
                        ui.label(tf(
                            "Geimpft: {given} | Nächste fällig: {due}",
                            &[("given", &v.date_given), ("due", &v.next_due)],
                        ));
                        if !v.notes.is_empty() {
                            ui.label(&v.notes);
                        }
                    });
                    ui.add_space(4.0);
                }
            }
        }
    });
}

pub fn ui_travel(ui: &mut Ui, cache: &mut PortraitCache, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Reisen mit Hund (Wien vs. Tokio & Europa)"),
        &t("Wo kommt dein Hund überall rein, und wo ist es extrem streng?"),
    );
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            ("australian-shepherd", false, "Abenteuer in Europa"),
            ("havaneser", false, "Reisen mit Kleinhund"),
            ("samojede", false, "Skandinavien & Natur"),
        ],
        235.0,
        170.0,
    );

    ScrollArea::vertical().show(ui, |ui| {
        for d in travel_destinations() {
            let color = if d.dog_friendliness_score >= 75 {
                pal.good
            } else if d.dog_friendliness_score >= 50 {
                pal.warn
            } else {
                pal.danger
            };
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    skins::status_led(ui, color);
                    pill_badge(
                        ui,
                        &format!("{}/100", d.dog_friendliness_score),
                        color,
                        on_badge(color),
                    );
                    ui.label(RichText::new(t(&d.city_or_country)).strong().size(16.0));
                    ui.label(RichText::new(format!("- {}", t(&d.rating_label))).color(color));
                });
                ui.add_space(4.0);
                ui.label(RichText::new(t("Öffis & Transport:")).strong());
                ui.label(t(&d.transit_rules));
                ui.label(RichText::new(t("Restaurants & Geschäfte:")).strong());
                ui.label(t(&d.restaurants_shops));
                ui.label(RichText::new(t("Einreisebestimmungen:")).strong());
                ui.label(t(&d.entry_requirements));
                ui.label(RichText::new(t("Lokale Tipps:")).strong());
                ui.label(t(&d.local_tips));
            });
            ui.add_space(5.0);
        }

        ui.add_space(6.0);
        skins::skin_card(ui, skin_pal, |ui| {
            ui.label(
                RichText::new(t("Reise-Packliste für den Hund"))
                    .strong()
                    .size(15.0),
            );
            for item in travel_packing_list() {
                ui.label(format!("- {}", t(item)));
            }
        });
    });
}

pub fn ui_senior_dogs(ui: &mut Ui, cache: &mut PortraitCache, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Abteilung Alte Hunde (Senioren-Betreuung)"),
        &t("Arthrose, Hunde-Demenz (CCD), Herz/Nieren-Check, Ernährung & würdevoller Abschied"),
    );
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            ("golden-retriever", false, "Würdevolles Altern"),
            ("leonberger", false, "Gelenkschutz & Komfort"),
            ("cavalier-king-charles", false, "Regelmäßiger Herz-Check"),
        ],
        235.0,
        170.0,
    );

    ScrollArea::vertical().show(ui, |ui| {
        for sec in senior_dog_sections() {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.label(
                    RichText::new(t(&sec.title))
                        .strong()
                        .size(15.5)
                        .color(pal.accent),
                );
                ui.label(t(&sec.summary));
                ui.add_space(4.0);
                for tip in &sec.tips {
                    ui.label(format!("- {}", t(tip)));
                }
            });
            ui.add_space(5.0);
        }
    });
}

pub fn ui_medical_and_insurance(
    ui: &mut Ui,
    st: &mut CareState,
    cache: &mut PortraitCache,
    skin_pal: &SkinPalette,
) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Medizin, Tierspitäler & Hundeversicherung"),
        &t("Typische Probleme (HD, Schliafhansel, Allergien), Praxen/Tierspitäler & Haftpflicht/Gesundheit"),
    );
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            ("labrador-retriever", false, "Vorsorge & Gelenke"),
            ("deutscher-schaeferhund", false, "HD/ED-Check & Spitäler"),
            (
                "franzoesische-bulldogge",
                false,
                "Atemwege & OP-Versicherung",
            ),
        ],
        235.0,
        170.0,
    );

    ui.horizontal_wrapped(|ui| {
        ui.selectable_value(
            &mut st.medical_tab,
            MedicalTab::Problems,
            t("Typische Probleme (HD, Schliafhansel, Allergien)"),
        );
        ui.selectable_value(
            &mut st.medical_tab,
            MedicalTab::ClinicsAndHospitals,
            t("Praxen, Überweisung & Tierspitäler"),
        );
        ui.selectable_value(
            &mut st.medical_tab,
            MedicalTab::Insurance,
            t("Haftpflicht & Krankenversicherung"),
        );
    });
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| match st.medical_tab {
        MedicalTab::Problems => {
            for m in medical_problems() {
                let urg_col = if m.urgency.contains("AKUT") || m.urgency.contains("HOCH") {
                    pal.danger
                } else {
                    pal.warn
                };
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        skins::status_led(ui, urg_col);
                        ui.label(RichText::new(t(&m.name)).strong().size(15.5));
                        pill_badge(ui, &t(&m.urgency), urg_col, on_badge(urg_col));
                    });
                    ui.label(
                        RichText::new(tf(
                            "Häufig betroffen: {breeds}",
                            &[("breeds", &t(&m.affected_breeds))],
                        ))
                        .color(pal.text_muted),
                    );
                    ui.label(RichText::new(t("Symptome:")).strong());
                    ui.label(t(&m.symptoms));
                    ui.label(RichText::new(t("Vorbeugung & Handeln:")).strong());
                    ui.label(t(&m.prevention_and_action));
                });
                ui.add_space(5.0);
            }
        }
        MedicalTab::ClinicsAndHospitals => {
            for c in vet_clinics() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        skins::status_led(
                            ui,
                            if c.emergency_24h {
                                pal.danger
                            } else {
                                pal.good
                            },
                        );
                        pill_badge(
                            ui,
                            &t(&c.tier_type),
                            if c.emergency_24h {
                                pal.danger
                            } else {
                                pal.accent_soft
                            },
                            if c.emergency_24h {
                                on_badge(pal.danger)
                            } else {
                                pal.accent
                            },
                        );
                        ui.label(RichText::new(t(&c.name)).strong().size(15.0));
                    });
                    ui.label(
                        RichText::new(tf(
                            "Region: {region} | Schwerpunkte: {spec}",
                            &[("region", &t(&c.region)), ("spec", &t(&c.specialties))],
                        ))
                        .color(pal.text_muted),
                    );
                    ui.label(t(&c.when_to_go));
                });
                ui.add_space(5.0);
            }
        }
        MedicalTab::Insurance => {
            for ins in insurance_providers() {
                skins::skin_card(ui, skin_pal, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(t(&ins.name)).strong().size(15.0));
                        pill_badge(ui, &t(&ins.monthly_eur), pal.accent_soft, pal.accent);
                    });
                    ui.label(RichText::new(t(&ins.category)).color(pal.good));
                    ui.label(tf("Deckung: {cov}", &[("cov", &t(&ins.coverage))]));
                    ui.label(tf(
                        "Wartezeit: {wait}",
                        &[("wait", &t(&ins.waiting_period))],
                    ));
                    ui.label(RichText::new(t(&ins.notes)).color(pal.text_muted));
                });
                ui.add_space(5.0);
            }
        }
    });
}

pub fn ui_behavior_problems(ui: &mut Ui, cache: &mut PortraitCache, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Hunde-Probleme ohne Beschönigung"),
        &t("Angst, Artgenossen- & Leinenaggression, 'Monster hinterm Zaun', Ressourcenverteidigung & Jagdtrieb"),
    );
    render_photo_banner(
        ui,
        skin_pal,
        cache,
        &[
            (
                "deutscher-schaeferhund",
                false,
                "Territorial & Zaun-Management",
            ),
            ("jack-russell", false, "Jagdtrieb & Leinenpöbeln"),
            (
                "mischling-tierheim",
                false,
                "Angsthunde & Sicherheitsgeschirr",
            ),
        ],
        235.0,
        170.0,
    );

    ScrollArea::vertical().show(ui, |ui| {
        for prob in behavior_problems() {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal_wrapped(|ui| {
                    skins::status_led(ui, pal.danger);
                    pill_badge(ui, &t(&prob.severity), pal.danger, on_badge(pal.danger));
                    ui.label(
                        RichText::new(t(&prob.title))
                            .strong()
                            .size(16.0)
                            .color(pal.text_primary),
                    );
                });
                ui.add_space(4.0);
                ui.label(RichText::new(t("Typische Anzeichen:")).strong());
                ui.label(t(&prob.symptoms));
                ui.label(RichText::new(t("Warum es passiert:")).strong());
                ui.label(t(&prob.why_it_happens));
                ui.colored_label(
                    pal.good,
                    tf(
                        "Management & Lösung: {text}",
                        &[("text", &t(&prob.management_and_solution))],
                    ),
                );
            });
            ui.add_space(6.0);
        }
    });
}

pub fn ui_working_dogs(ui: &mut Ui, cache: &mut PortraitCache, skin_pal: &SkinPalette) {
    let pal = palette_from_skin(skin_pal);
    hero_header(
        ui,
        skin_pal,
        &t("Arbeitshunde & Gebrauchshunde (Working Dogs)"),
        &t("Hütehunde, Jagdhunde, Rettungshunde, Polizei, Assistenz, Herdenschutz & Schlittenhunde"),
    );

    ScrollArea::vertical().show(ui, |ui| {
        for role in working_dog_roles() {
            skins::skin_card(ui, skin_pal, |ui| {
                ui.horizontal(|ui| {
                    render_breed_photo_card(
                        ui,
                        skin_pal,
                        cache,
                        &role.photo_breed_id,
                        false,
                        245.0,
                        180.0,
                        None,
                    );
                    ui.add_space(12.0);
                    ui.vertical(|ui| {
                        ui.label(
                            RichText::new(t(&role.role_name))
                                .strong()
                                .size(17.0)
                                .color(pal.text_primary),
                        );
                        ui.label(
                            RichText::new(tf(
                                "Typische Rassen: {breeds}",
                                &[("breeds", &t(&role.typical_breeds))],
                            ))
                            .color(pal.accent),
                        );
                        ui.add_space(4.0);
                        ui.label(t(&role.what_they_do));
                        ui.add_space(4.0);
                        ui.colored_label(
                            pal.warn,
                            tf(
                                "Alltags-Check: {text}",
                                &[("text", &t(&role.family_reality_check))],
                            ),
                        );
                    });
                });
            });
            ui.add_space(6.0);
        }
    });
}
