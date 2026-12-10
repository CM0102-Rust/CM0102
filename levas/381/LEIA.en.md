# Batch 381 — the Swedish Second Division's own data in the saved game; loading the database: the index, the tables, the spare rows and the fixes of the people

**Routines:**
- `swe_second_load_extra_data()` = 0x8936e0 (swe_second.cpp, thiscall, ret 4): reads from the Swedish Second Division temporary file the ids of the twelve lower division clubs kept to go up;
- `swe_second_save_extra_data()` = 0x893700 (swe_second.cpp, thiscall, ret 4): writes into the Swedish Second Division temporary file the ids of the twelve lower division clubs kept to go up;
- `load_database()` = 0x528540 (Database.cpp, cdecl): loads the database from index.dat and the table files, from the Data folder (fread) or from the saved game's container (zread). Frees everything first; the language files go to the temporary folder (from the save, extracted; from the folder, copied; without the configured language's file the language goes back to 0). index.dat has the two reserve counts, the 22 entries and, with the extension, the clubs' English name index and the names language (without it, language 0); missing or short, returns 0. In the separate layout each table has its own malloc; in the linked one, a few blocks (GlobalAlloc for the people history, the shared block and the staff competition history) with the tables inside in a fixed order, 127 reserve competitions, 23,000 free people (classification 6) with free non-player sheets (only without the extension), 16 minus the index's reserve spare rows of people, names, sheets and preferences, and a slack of 0x52d people and player sheets. Reads each file with its table's reader (a missing file or a short read returns 0; the people history and the staff competition history are optional). Converts a version 1 staff.dat (157 to 110 bytes, the preferences into a new table). In the linked layout turns the ids into pointers; in the separate one numbers the nation competitions and their history. Then fixes each person (extinct club, reserves, goals without caps, joined the club before 1998 becomes 1/8/1997, jobs 7 become 6, national manager without a sheet, missing nation by club, national team or draw, jobs without sheets, missing names by the empty common name, national job without a nation) and, without the extension, gives each of the last national teams (one per nation) half the reputation of its nation's national team and takes the "Reserve" division off the clubs. Last, the fixed keys. Returns 1. Defects of the original: the version 1 conversion never writes the people's +0x6d; a missing optional file closes a null stream;

**How it was compared:** real comparison on every routine (original and Rust from the same state, with the regions the routine touches).

**Result** (`cadeia.txt`):
- **Save proof** (the `.qst` saved in Rust mode with and without the batch's routines, outside the bytes that vary on their own, and the holiday save loaded to 2001-08-28 with and without them, same fingerprint; the mutations also went through it): EQUAL (21921012 bytes); carga EQUAL (parou em 2001-239, 718292479 sorteios, impressao 094a31100eb0c90f).
- **Mutations (2):** 2 caught.
- **Real game comparing to 2002-01-01:** 0 divergences (edcdf8bf).
- **Rust ×2 and original careers to 2002-06-01:** Rust ×2 4055a38a, original 60c1193e (recorded; does not block the batch since 31/10/2026). Garbage detector: equal.

**Redo**, on top of batch 380's commit:
1. `python integrar.py`
2. `cargo build --release` and copy the DLL to `jogo_testes/`
3. `bash engenharia-reversa/cadeia.sh 381`

**Fields touched:**
- index.dat entry (67 bytes, g_index_dat_entries 0xae1a80): +0 file name (51), +0x33 table id, +0x37 count, +0x3b start in the file, +0x3f version; reads (load_database)

**Of interest to:** SGE, CMRTE
