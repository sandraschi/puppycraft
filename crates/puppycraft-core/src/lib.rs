pub mod command;
pub mod encyclopedia;
pub mod error;
pub mod knowledge;
pub mod llm;
pub mod models;
pub mod photo;
pub mod skills;
pub mod store;

#[cfg(test)]
mod tests {
    use crate::command::{dispatch_tool, tools_list};
    use crate::encyclopedia::{all_breeds, match_breeds};
    use crate::knowledge::calculate_chocolate_toxicity;
    use crate::models::MatchProfile;
    use crate::skills::{skill_by_uri, skills_list};
    use crate::store::PuppyStore;
    use serde_json::json;

    #[test]
    fn match_oldie_recommends_calm_small_dogs() {
        let p = MatchProfile::preset("oldie");
        let res = match_breeds(&p);
        assert!(!res.is_empty());
        assert!(res[0].score >= 80);
        // Border Collie should score significantly lower than Cavalier/Bichon/Havaneser for a lonely senior
        let border = res.iter().find(|r| r.breed.id == "border-collie");
        assert!(border.is_some());
        if let Some(bc) = border {
            assert!(bc.score < res[0].score);
        }
    }

    #[test]
    fn match_family_kids_cat_penalizes_high_prey_drive() {
        let p = MatchProfile::preset("family_kids_cat");
        let res = match_breeds(&p);
        let golden = res.iter().find(|r| r.breed.id == "golden-retriever");
        let jack = res.iter().find(|r| r.breed.id == "jack-russell");
        assert!(golden.is_some() && jack.is_some());
        if let (Some(g), Some(j)) = (golden, jack) {
            assert!(g.score > j.score);
        }
    }

    #[test]
    fn chocolate_calculator_detects_danger() {
        let safe = calculate_chocolate_toxicity(25.0, 10.0, "milk");
        assert!(safe.mg_per_kg < 5.0);
        let toxic = calculate_chocolate_toxicity(5.0, 100.0, "dark_70");
        assert!(toxic.mg_per_kg > 100.0);
    }

    #[test]
    fn store_roundtrip_diary_and_calendar() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let id = store.add_diary(
            "Beppo",
            "2026-11-15",
            "Parkrunde",
            "Brav gehört!",
            "Stolz",
            "Training",
            Some(6.9),
            None,
        )?;
        assert!(id > 0);
        let list = store.list_diary(10)?;
        assert!(list.iter().any(|e| e.title == "Parkrunde"));

        let cal_id = store.add_sitter_event(
            "Beppo",
            "Tante Mia",
            "Verwandte",
            "2026-12-01",
            "2026-12-03",
            "Trockenfutter",
            "2x Gassi",
            "Dr. Muster",
        )?;
        assert!(cal_id > 0);
        Ok(())
    }

    #[test]
    fn bundled_skills_meet_standard_and_tool_refs_exist() {
        let skills = skills_list();
        assert_eq!(skills.len(), 2);
        let tool_names: Vec<&str> = tools_list().into_iter().map(|t| t.name).collect();
        let mut total_bytes = 0usize;

        for s in skills {
            total_bytes += s.skill_md.len();
            assert!(s.skill_md.len() <= 12_288);
            assert!(s.description.len() <= 200);
            assert!(s.skill_md.contains(&format!("name: {}", s.name)));
            let by_uri = skill_by_uri(&format!("skill://{}/SKILL.md", s.name));
            assert!(by_uri.is_ok());

            // Every `puppycraft_*` in backticks must be a real tool
            for part in s.skill_md.split('`') {
                if part.starts_with("puppycraft_") {
                    assert!(
                        tool_names.contains(&part),
                        "unknown tool referenced in skill {}: {}",
                        s.name,
                        part
                    );
                }
            }
        }
        assert!(total_bytes <= 40_960);
    }

    #[test]
    fn dispatch_status_and_travel() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let st = dispatch_tool(&store, "puppycraft_status", &json!({}))?;
        assert_eq!(st["breeds_count"], all_breeds().len());
        let media = crate::knowledge::media_dogs();
        assert!(media.len() >= 12);
        assert!(media.iter().any(|m| m.name.contains("Rin Tin Tin")));
        assert!(media.iter().any(|m| m.name.contains("Lassie")));
        assert!(media.iter().any(|m| m.name.contains("Kommissar Rex")));
        let traps = crate::knowledge::cuddly_trap_breeds();
        assert!(traps.len() >= 7);
        assert!(traps.iter().any(|t| t.breed_name.contains("Chow-Chow")));

        let tokio = dispatch_tool(
            &store,
            "puppycraft_travel_guide",
            &json!({ "destination": "Tokio" }),
        )?;
        let arr = tokio["destinations"]
            .as_array()
            .ok_or("missing destinations array")?;
        assert_eq!(arr.len(), 1);
        assert!(arr[0]["dog_friendliness_score"].as_u64().unwrap_or(100) < 30);
        Ok(())
    }

    #[test]
    fn store_vet_visits_parks_and_sitter_lifecycle() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let vid = store.add_vet_visit(
            "Beppo",
            "2026-11-15",
            "Tierklinik Wien",
            "Jahrescheck",
            "Alles top, 6.8 kg",
            65.0,
        )?;
        assert!(vid > 0);
        assert_eq!(store.list_vet_visits()?.len(), 1);

        let pid = store.add_park_spot(
            "Wienerberg Hundezone",
            "Wien 10",
            true,
            true,
            5,
            "Viel Platz",
        )?;
        assert!(pid > 0);
        assert!(store.list_park_spots()?.len() >= 3);

        let sid = store.add_sitter_event(
            "Beppo",
            "Opa Franz",
            "Verwandter",
            "2026-12-10",
            "2026-12-11",
            "180g",
            "2x",
            "Dr. Muster",
        )?;
        store.update_sitter_status(sid, "Bestätigt")?;
        let evs = store.list_sitter_events()?;
        assert!(evs.iter().any(|e| e.id == sid && e.status == "Bestätigt"));
        store.delete_sitter_event(sid)?;
        let evs2 = store.list_sitter_events()?;
        assert!(!evs2.iter().any(|e| e.id == sid));
        Ok(())
    }

    #[test]
    fn every_skill_folder_is_bundled() -> Result<(), Box<dyn std::error::Error>> {
        let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let skills_dir = manifest_dir.join("..").join("..").join("skills");
        let bundled: Vec<&str> = skills_list().iter().map(|s| s.name).collect();
        for entry in std::fs::read_dir(&skills_dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                let name = entry.file_name().to_string_lossy().to_string();
                assert!(
                    bundled.contains(&name.as_str()),
                    "skill folder '{name}' is missing from SKILLS bundle"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn travel_splits_uk_ireland_and_scandinavia_with_breed_bans() {
        let dests = crate::knowledge::travel_destinations();
        assert!(!dests.iter().any(|d| d.id == "norwegen-uk"));
        let uk_ie = dests.iter().find(|d| d.id == "uk-irland");
        let scand = dests.iter().find(|d| d.id == "skandinavien");
        assert!(uk_ie.is_some());
        assert!(scand.is_some());
        if let Some(u) = uk_ie {
            assert!(u.entry_requirements.contains("XL Bully"));
            assert!(u.entry_requirements.contains("Bandwurm"));
        }
        if let Some(s) = scand {
            assert!(s.entry_requirements.contains("Dänemark"));
            assert!(s.entry_requirements.contains("NORWEGEN"));
        }
    }

    #[test]
    fn vienna_legal_and_travel_cover_hundezone_and_poo_bags() {
        let rules = crate::knowledge::legal_rules();
        let vienna = rules.iter().find(|r| r.region.contains("Wien"));
        assert!(vienna.is_some());
        if let Some(v) = vienna {
            assert!(v.details.contains("OHNE Maulkorb"));
            assert!(v.details.contains("Sackerl"));
        }
        let bully = rules.iter().find(|r| r.topic.contains("XL Bully"));
        assert!(bully.is_some());
        if let Some(b) = bully {
            assert!(b.details.contains("AmStaff"));
            assert!(b.details.contains("Bully XXL"));
        }
    }

    #[test]
    fn encyclopedia_has_thirty_breeds_with_valid_ranges() {
        let breeds = all_breeds();
        assert_eq!(breeds.len(), 30);
        assert!(breeds
            .iter()
            .all(|b| !b.id.is_empty() && b.weight_kg_min <= b.weight_kg_max));
    }

    #[test]
    fn senior_medical_insurance_and_clinics_are_populated() {
        assert!(!crate::knowledge::senior_dog_sections().is_empty());
        assert!(!crate::knowledge::medical_problems().is_empty());
        assert!(!crate::knowledge::vet_clinics().is_empty());
        assert!(!crate::knowledge::insurance_providers().is_empty());
    }

    #[test]
    fn llm_default_config_never_hardcodes_model() {
        let cfg = crate::llm::LlmConfig::default();
        assert!(cfg.model.is_empty());
    }

    #[test]
    fn dispatch_breed_info_and_toxic_check_work() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let golden = dispatch_tool(&store, "puppycraft_breed_info", &json!({"query": "Golden"}))?;
        assert!(golden.to_string().contains("Golden Retriever"));
        let tox = dispatch_tool(
            &store,
            "puppycraft_toxic_check",
            &json!({"substance": "Schokolade", "dog_weight_kg": 10.0, "chocolate_grams": 80.0, "cocoa_type": "dark_70"}),
        )?;
        assert!(tox.to_string().contains("mg_per_kg"));
        Ok(())
    }

    #[test]
    fn dispatch_diary_and_calendar_tools_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let _ = dispatch_tool(
            &store,
            "puppycraft_diary_add",
            &json!({"dog_name": "Beppo", "title": "Prater", "note": "Super brav"}),
        )?;
        let list = dispatch_tool(&store, "puppycraft_diary_list", &json!({"limit": 5}))?;
        assert!(list.to_string().contains("Prater"));
        let _ = dispatch_tool(
            &store,
            "puppycraft_calendar_add",
            &json!({"sitter_name": "Oma", "start_date": "2026-12-30", "end_date": "2026-12-31"}),
        )?;
        let cal = dispatch_tool(&store, "puppycraft_calendar_list", &json!({}))?;
        assert!(cal.to_string().contains("Oma"));
        Ok(())
    }

    #[test]
    fn dispatch_vaccine_vet_and_parks_tools_work() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let _ = dispatch_tool(
            &store,
            "puppycraft_vaccine_add",
            &json!({"vaccine_name": "Tollwut", "date_given": "2026-12-01", "next_due": "2029-12-01"}),
        )?;
        let vax = dispatch_tool(&store, "puppycraft_vaccine_list", &json!({}))?;
        assert!(vax.to_string().contains("Tollwut"));
        let _ = dispatch_tool(
            &store,
            "puppycraft_vet_add",
            &json!({"reason": "Jahrescheck", "cost_eur": 85.0}),
        )?;
        let vets = dispatch_tool(&store, "puppycraft_vet_list", &json!({}))?;
        assert!(vets.to_string().contains("Jahrescheck"));
        let parks = dispatch_tool(&store, "puppycraft_parks_list", &json!({}))?;
        assert!(parks.is_object() || parks.is_array());
        Ok(())
    }

    #[test]
    fn dispatch_legal_and_travel_filter_by_region() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let wien = dispatch_tool(
            &store,
            "puppycraft_travel_guide",
            &json!({"destination": "Wien"}),
        )?;
        assert!(wien.to_string().contains("Wien"));
        let legal = dispatch_tool(&store, "puppycraft_legal_guide", &json!({"region": "Wien"}))?;
        assert!(legal.to_string().contains("Hundeführschein"));
        Ok(())
    }

    #[test]
    fn dispatch_skill_read_lists_and_reads_skills() -> Result<(), Box<dyn std::error::Error>> {
        let store = PuppyStore::open_in_memory()?;
        let listed = dispatch_tool(&store, "puppycraft_skill_read", &json!({}))?;
        assert!(listed.to_string().contains("puppycraft"));
        Ok(())
    }

    #[test]
    fn behavior_problems_training_and_working_dogs_are_comprehensive() {
        let probs = crate::knowledge::behavior_problems();
        assert!(probs.len() >= 7);
        assert!(probs.iter().any(|p| p.title.contains("Angst")));
        assert!(probs.iter().any(|p| p.title.contains("Leinenaggression")));
        assert!(probs
            .iter()
            .any(|p| p.title.contains("Territorialaggression")));

        let train = crate::knowledge::training_deep_dive();
        assert!(train.len() >= 6);
        assert!(train.iter().any(|t| t.title.contains("Stubenreinheit")));
        assert!(train.iter().any(|t| t.title.contains("älteren Hunden")));

        let work = crate::knowledge::working_dog_roles();
        assert!(work.len() >= 7);
        assert!(work.iter().any(|w| w.role_name.contains("Hüte-")));
        assert!(work.iter().any(|w| w.role_name.contains("Rettungs-")));
    }
}
