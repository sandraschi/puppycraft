# PuppyCraft Help

PuppyCraft helps you choose and keep a dog: a 30-breed encyclopedia with a matcher, care,
medical, legal and travel guidance for the DACH region and the EU, a diary, a sitter calendar and
a chat grounded in bundled skills.

## Get Started

### First steps

1. **Start the window** with `start.bat` (or `cargo run -p puppycraft-app`).
2. **Match breeds** for your household with a preset (oldie, family_kids_cat, almoehi,
   city_single, sporty).
3. **Read a breed profile** and compare puppy and adult portraits.
4. **Check the legal and travel rules** for where you live or want to go.
5. **Keep a diary** and record vaccinations and vet visits.

## Functions

- **Breed encyclopedia and matcher** (30 breeds with puppy and adult portraits, resizable detail split, A-vs-B comparison, and the Cuddly-Looking Trap / Teddybär-Falle tab for Chow-Chow, Akita, Shar-Pei, Corgi, and working breeds).
- **Dogs in Media & Film** (Rin Tin Tin, Lassie, Kommissar Rex, Hachiko, Beethoven, Snoopy, Idefix, Struppi, Marley, Balto & Togo, plus the Lassie / 101 Dalmatians effect warning).
- **Legal and travel guides** for Vienna (Hundezonen without muzzles, free poo bag dispensers, Sachkunde/Hundeführschein), Germany, Switzerland, Italy, Croatia, UK & Ireland, Scandinavia, and Japan -- including breed bans and the XL Bully ("Bully XXL") & fighting-dog safety warning.
- **Senior dogs, medical problems, vet clinics/hospitals & insurance** (HD, Schliafhansel, allergies, liability & health coverage).
- **Toxic check**: is this food or plant dangerous for a dog?
- **Diary, sitter calendar, vaccination and vet records** in a local SQLite database.
- **Photo studio** for simple local image edits.
- **Dog parks** list.
- **Chat** (`Ctrl+J`) grounded in the bundled skills, plus **LLM & Settings** (`Ctrl+,`) with live Ollama/LM Studio discovery and cloud BYOK.

## Usage (GUI, CLI & MCP)

### In the window

Pick a page, use the matcher and the encyclopedia, open the chat with Ctrl+J. F1 opens the
guide, Ctrl+K the command palette.

### CLI

```powershell
puppycraft status --json
puppycraft match --preset oldie
puppycraft travel Wien
puppycraft toxic Schokolade
```

### MCP

`puppycraft mcp` serves tools such as `puppycraft_match_breeds`, `puppycraft_breed_info`,
`puppycraft_travel_guide`, `puppycraft_legal_guide`, `puppycraft_toxic_check` and the diary,
calendar, vaccine and vet tools, plus the skills as `skill://` resources.

## Tips & Tricks

- Start with the matcher before falling for a breed's photo.
- Check travel rules weeks before a trip; some need vaccinations in advance.
- Record each vaccination with its date so the next one is easy to plan.
- Use the sitter calendar to share who walks the dog when.
- `puppycraft skills list` shows what the chat knows.

## Common Pitfalls & Safety

- **Not a vet.** The toxic check and the care pages are guidance; call a vet or poison hotline in
  an emergency.
- **Legal and travel rules change**; confirm with the official source before you travel or buy.
- **A cloud chat model** receives your questions; a local model keeps them on your machine.
- **Your records** live in a local folder (`PUPPYCRAFT_DATA` to move it); back them up.

## Planned Extensions

Tracked in [docs/gaps.md](docs/gaps.md) (as of 2026-12-28):

- Migrate remaining inline German UI literals in `puppycraft-app` to full `craft-i18n` `@id` lookups for bilingual EN/DE switching.
- Add headless egui UI snapshot tests and coverage reporting once `cargo-llvm-cov` is installed.

## Other Crafts

- **KittyCraft** is the sibling app for cats; no data passes between them.
- No other craft exchanges data with PuppyCraft (as of 2026-12-13).
