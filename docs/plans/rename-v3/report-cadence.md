# Report: rename v3 (arc 1)

**Implementer:** Cadence
**Branch/worktree:** feature/rename-v3 (dari origin/main c186584), repo compiler
**SHA:** N/A (commit dilarang oleh brief; seluruh perubahan ada di working
tree, base c186584)
**Siklus:** 1/3

## Ringkasan perubahan

Satu `vdl rename OLD NEW` kini memetakan OLD dan seluruh descendant
(closure prefix dengan batas titik) secara atomik:

- **Closure dan mapping** (`src/rename.rs`): `in_closure(id, prefix)` dan
  `map_id(id, old, new)`; satu fungsi mapping dipakai untuk ID, refs, inline
  refs, include, package header, dan import target. `a.b` tidak menyenggol
  `a.b2` (uji unit `map_id_respects_dot_boundaries`).
- **Span baru** (`src/model/mod.rs`, `src/parser/schema.rs`,
  `src/project/loader.rs`): `PackageDecl { name, span, source_location }`
  per file, dikumpulkan ke `SchemaDoc.packages`; `ImportDecl.target_span`
  (span identifier path, bukan keyword). `split_package` mengembalikan
  `Option<PackageDecl>`.
- **Simulate lengkap**: model pasca-rename memetakan `packages`,
  `imports`, `entity.package`, `entity.imports`, semua refs/inline, dan
  include yang resolvable. Semua pemeriksaan resolusi dihitung di model
  simulasi lewat `resolve_short_name` / `resolve_include_candidates` yang
  sudah ada.
- **Edit baru**: `EditKind::Package` dan `EditKind::Import` (wildcard
  mempertahankan titiknya; alias tidak disentuh). Declaration dibuat untuk
  setiap anggota closure; refs dan include hanya dibuat bila
  `map_id(id) != id`, dan bare ref dengan segmen lokal tak berubah tidak
  disentuh sama sekali.
- **Guard baru**: setiap ID hasil mapping tidak boleh menabrak entity di
  luar closure (case-insensitive); bare ref harus menyelesaikan ke target
  yang sama di model simulasi, kalau tidak refuse dengan file:baris dan
  saran ("add an explicit import or use the quoted full ID"). Refusal
  "explicit import must be updated manually" diganti rewrite sesuai
  keputusan plan poin 3; refs lewat alias dijaga tetap apa adanya lewat
  `spelled_through_alias`.
- **PathMap terpusat** (`PathMap`): seluruh move (folder + file) direncanakan
  sekali; pemindaian folder meliputi seluruh tree di bawah project root
  (bukan hanya parent chain dan satu sibling); `resolve(path)` memetakan
  ancestor secara transitif; `apply()` menjalankan folder dangkal dulu lalu
  file; sumber hilang atau tujuan sudah ada = error keras dengan path.
  Cek kollision plan-time memakai pemetaan inverse agar parent tujuan
  diperiksa di lokasi asalnya (perilaku v2 dipertahankan).
- **Audit pasca-apply di `cmd_rename`** (`src/cli/mod.rs`): setiap tujuan
  PathMap wajib ada di disk; setelah reload tidak boleh ada entity ber-ID
  lama; folder bernama segmen lama (case-insensitive) yang tidak dipetakan
  = warning eksplisit.
- **Dry-run**: detail per edit v2 dipertahankan; tambahan tabel pemetaan ID
  (`id mapping (N entity ID(s)):` + baris `old -> new`) dan total per
  kategori (`edit totals: declaration D, reference R, include I, package P,
  import M`).

## Bukti Gap B (repro gagal duluan, langkah 7)

Baseline = binary build dari `git archive c186584` ke scratch dir di luar
repo (`/tmp/vld-baseline`, tidak menyentuh state repo).

**H1 (head file tidak bernama `<id-lokal>.vdl`) — TERKONFIRMASI.**
Layout: `model.vdl` berisi `p.attack-vectors`, folder `attack-vectors/`
berisi `child.vdl`. Output baseline:

```
✓ Renamed "p.attack-vectors" → "p.vessel" across 1 file(s).
vessel/child.vdl exists: NO
attack-vectors folder still exists: YES
✓ Validated 3 files, 2 entities. No errors.
```

Folder skip diam, validate tetap hijau: persis gejala Gap B.

**H2 (folder bernama segmen lama di kedalaman lain) — TERKONFIRMASI.**
Layout: `attack-vectors.vdl` di root, folder di
`docs/archive/attack-vectors/`. Output baseline:

```
✓ Renamed "p.attack-vectors" → "p.vessel" across 1 file(s).
docs/archive/vessel/child.vdl exists: NO
docs/archive/attack-vectors still exists: YES
✓ Validated 3 files, 2 entities. No errors.
```

**H3 (`collect_include_edits` senyap saat lex gagal / offset tidak ketemu)
— TIDAK TERKONFIRMASI.** Tidak ada repro alami: (a) kegagalan lex tidak
dapat dijangkau lewat CLI karena `load_schema_project` sudah me-lex dan
menolak tiap sumber sebelum rename jalan, dan `collect_include_edits`
me-lex ulang byte yang sama; (b) offset tidak mungkin meleset secara alami
karena `body_include_directives` memindai body hasil dedent yang konten
barisnya identik dengan region mentah. Sesuai brief, tidak direkayasa;
dicatat sebagai temuan. Pola skip diam tetap ada sebagai defensif dan
kini dideklarasi `shortcut:` di `src/rename.rs` (fungsi
`collect_include_edits`).

Setelah implementasi PathMap: test H1/H2
(`rename_v3_moves_the_chain_folder_when_the_head_file_has_another_name`,
`rename_v3_moves_chain_named_folders_at_any_depth`) hijau.

## Test

`cargo test` penuh: 327 passed, 0 failed (195 lib, 30 cli, 5 export,
10 graph, 39 project, 25 rename, 19 schema, 1 snapshot, 2 split, 1
doctest lainnya).

Test baru di `tests/rename_test.rs` (8):

1. `rename_v3_moves_the_whole_chain_and_stays_valid` (langkah 2, Gap A + C)
2. `rename_v3_refuses_a_bare_reference_that_would_resolve_differently`
3. `rename_v3_refuses_mappings_that_collide_outside_the_closure`
4. `rename_v3_moves_the_chain_folder_when_the_head_file_has_another_name` (H1)
5. `rename_v3_moves_chain_named_folders_at_any_depth` (H2)
6. `rename_v3_leaves_no_entity_under_the_old_ids` (audit ID lama)
7. `rename_v3_warns_about_folders_still_carrying_the_old_name` (audit folder stale)
8. `rename_v3_dry_run_prints_mapping_totals_and_writes_nothing` (langkah 10)

Test unit baru di `src/rename.rs` (5): `map_id_respects_dot_boundaries`,
`path_map_resolve_maps_moved_ancestors`,
`path_map_apply_fails_when_the_source_is_missing`,
`path_map_apply_fails_when_the_destination_exists`,
`simulate_maps_package_headers_and_imports`.

### Test v2 yang disentuh (tercatat, dengan alasan)

- `rename_rejects_non_local_declaration_and_stale_explicit_import`
  menjadi `rename_rejects_non_local_declarations_and_rewrites_explicit_imports`:
  plan poin 3 memutuskan explicit import ikut di-rewrite, jadi refusal lama
  ("explicit import must be updated manually") diganti assertion rewrite
  (import target baru, alias dan `[ target ]` tetap, validate hijau).
- `rename_rejects_bare_reference_retargeting_through_wildcard_imports`:
  pesan refusal baru sesuai guard plan ("would resolve to ... add an
  explicit import or use the quoted full ID"); perilaku refuse tetap.
- `rename_v2_demo_preserves_forms_moves_paths_and_keeps_entity_count`:
  MERAH di baseline sebelum perubahan gue apa pun (environment:
  `core.autocrlf=true` mengubah fixture committed-LF menjadi CRLF di disk,
  dua assertion memakai `\n` literal). Diperbaiki dengan normalisasi
  `\r\n` sebelum matching; 17 test v2 kini hijau di mesin ini.

### Baseline gagal duluan (bukti langkah 2)

`cargo test --test rename_test rename_v3` di baseline (kode main c186584):

- `rename_v3_moves_the_whole_chain_and_stays_valid` gagal: header package
  file anak stale (`package soul.alignment.threat-model.attack-vectors`
  di path baru) = Gap A.
- `rename_v3_refuses_a_bare_reference_that_would_resolve_differently`
  gagal: baseline justru refuse dengan pesan lama "explicit import ...
  must be updated manually" = perilaku yang diganti plan.
- `rename_v3_refuses_mappings_that_collide_outside_the_closure` gagal:
  baseline sukses (tidak ada guard kollision untuk anak closure).

## Verifikasi (implementer)

- `cargo test --test rename_test` dijalankan tiap langkah yang menyentuh
  rename; hasil akhir 25 passed, 0 failed.
- `cargo test` penuh: 327 passed, 0 failed.
- `cargo clippy --tests`: warning di file yang disentuh identik baseline;
  satu-satunya perbedaan adalah geser nomor baris warning lama
  (`clone` pada `FilterMap` di parser/schema.rs 465 -> 486). Dua warning
  baru yang sempat muncul (needless_borrow, obfuscated_if_else) sudah
  dibereskan.
- `cargo fmt --check` per file (rustfmt --check --edition 2021):
  `src/rename.rs` bersih penuh; `src/cli/mod.rs` dan `tests/rename_test.rs`
  menyisakan hanya blok blok baseline yang tidak gue sentuh
  (cli/mod.rs 13 -> 8 blok, semua 5 blok di cmd_rename lama ikut terformat
  karena function body-nya ganti; rename_test.rs 11 -> 1 blok, blok itu
  milik baseline); `src/model/mod.rs` (7), `src/parser/schema.rs` (17),
  `src/project/loader.rs` (14) tidak berubah dari baseline.
- `vdl validate tests/fixtures/rename-v3` hijau di awal (8 file, 7 entity)
  sebelum perubahan apa pun.

## File berubah

- src/model/mod.rs (+PackageDecl, SchemaDoc.packages, ImportDecl.target_span)
- src/parser/schema.rs (split_package -> PackageDecl, target_span, packages di fragment/document)
- src/project/loader.rs (merge packages)
- src/rename.rs (closure, simulate penuh, guard, PathMap, EditKind::Package/Import, unit test)
- src/cli/mod.rs (cmd_rename: tabel pemetaan, total kategori, audit pasca-apply, stale_folders)
- tests/rename_test.rs (8 test v3 baru, 2 test v2 disesuaikan keputusan plan, fix CRLF baseline)
- tests/fixtures/rename-v3/ (8 file baru)
- docs/cli.md, docs/ROADMAP.md, AGENTS.md (dokumentasi rename v3)
- docs/plans/rename-v3/report-cadence.md (file ini)

## Shortcut

- `src/rename.rs` `collect_include_edits`: skip senyap bila re-lex gagal
  atau offset include tidak ketemu | revisit: rename saat ini hanya
  dijangkau lewat `load_schema_project` yang sudah me-lex dan menolak tiap
  sumber, jadi skip hanya defensif; bila ada entry point rename yang
  mem-bypass loader, kedua jalur itu wajib jadi error yang dilaporkan.
  (H3 tidak terkonfirmasi; tidak direkayasa sesuai brief.)

## Catatan lingkup dan artefak samping

- Tidak ada commit/push (dilarang brief). Semua perubahan ada di working
  tree feature/rename-v3, base c186584.
- Scratch verifikasi di luar repo (OS temp): `/tmp/vld-baseline` (build
  baseline untuk repro Gap B), `/tmp/repro*` dan `/tmp/repro-h1`/`-h2`
  (fixture repro), serta file probe sementara. Dibuat dan dibaca hanya
  untuk verifikasi; tidak menyentuh repo maupun repo lain. Pembersihan
  dengan `rm -rf` tidak dilakukan karena butuh konfirmasi (boundary).
- Sesi lain memegang voidlight-master-codex; tidak disentuh.

Status: DONE
Gate verdict: UNVERIFIED (menunggu `cargo test` penuh + dry-run rename v3
terhadap salinan fixture oleh controller, lalu dispatch Echo)
Verdict: deliverable langkah 1-12 selesai dan terverifikasi di sisi
implementer; gate menunggu verifikasi controller dan review Echo.

---

# Siklus 2 (2026-12-06): perbaikan temuan Echo review 1

**Siklus:** 2/3. Masukan: seksi Delta 1 di brief + temuan lengkap
`docs/plans/rename-v3/echo-review-1.md`. Ratifikasi controller untuk
`src/project/loader.rs` dicatat dan dihormati (tidak ada perubahan semantik
load selain metadata span).

## Hasil repro tiga temuan statis (dikerjakan duluan, sebelum kode)

1. **`import <new> as target` dengan new = keyword lexer (`text`)**
   TERKONFIRMASI. Test `rename_refuses_new_ids_the_parser_cannot_reimport`
   pada kode siklus 1: rename sukses menulis, lalu gagal di reload dengan
   `[use.vdl:2:1] Parse error: expected import path` — file sudah tertulis.
   Output:
   ```
   thread 'rename_refuses_new_ids_the_parser_cannot_reimport' panicked:
   Error: x [...]\use.vdl:2:1] Parse error: expected import path
   ```
2. **Offset include pada body dibuka `{` lalu CRLF** TIDAK TERKONFIRMASI.
   Test `rename_rewrites_first_line_include_after_crlf_opening_brace`
   (varian CRLF murni dan varian lone CR di body) hijau pada kode siklus 1
   tanpa perubahan apa pun; kedua include tercatat sebagai edit
   (`include 2`) dan ter-rewrite. Hipotesis misalignment
   `raw_line_offsets` tidak tereproduksi: setiap batas baris model
   berpasangan satu-satu dengan entri offset (`\r\n` dihitung satu batas,
   lone `\r` juga satu setelah normalisasi). Sesuai brief: tidak
   direkayasa; perbaikan struktural (hapus skip senyap) tetap dikerjakan,
   dan test dipertahankan sebagai regression guard.
3. **Portabilitas CRLF test v3** — mekanismenya sama dengan yang sudah
   terbukti merah di siklus 1 (`rename_v2_demo...` merah pada checkout
   `core.autocrlf=true`). Perbaikan struktural diterapkan: assertion
   package header head di `rename_v3_moves_the_whole_chain_and_stays_valid`
   kini memakai normalisasi `\r\n` yang sama dengan test v2.

## Perubahan per butir delta

1. **Deklarasi head-only.** Loop declaration edit diganti satu edit untuk
   head; descendant bare mengikuti package header yang di-rewrite (tanpa
   edit, tanpa output no-op `x -> x`), descendant ber-ejaan quoted/dotted
   full-ID REFUSE (`... declaration in <file> is spelled as a full ID and
   would keep the old ID; rename it manually`). Guard
   `ensure_declaration_remains_local` kembali persis v2 untuk head saja.
   Test yang mengunci pelanggaran diperbaiki: dry-run totals kini
   `declaration 1, reference 2, include 1, package 4, import 2`.
2. **Dry-run Import utuh.** Baris Import dicetak sebagai pernyataan
   lengkap memakai `RenamePlan.imports` (deklarasi asli yang di-rewrite):
   `Import: import soul...attack-vectors.* -> import soul...attack-surface.*`
   dan bentuk ` as alias` dipertahankan.
3. **Verifikasi splice sebelum tulis.** `verify_spliced_sources`:
   semua edit diaplikasikan in-memory per file, lalu di-lex dan di-parse
   dengan parser yang sama (`parse_schema_fragment`) sebelum tulisan
   pertama. Kegagalan =
   `the rewritten source does not parse: <file:line>` sebelum ada tulisan.
   Menggantikan andalan `word()`. Test: R1 di atas.
   **Koreksi (siklus 3):** kalimat sebelumnya menyebut "model dimuat
   ulang dari teks hasil" - itu lebih besar dari kode. Cakupan
   `verify_spliced_sources` adalah lex + parse per file hasil splice;
   pemeriksaan lintas file tetap milik `simulate()` dan reload
   ter-validated setelah write (adjudikasi Delta 2).
4. **Skip senyap dihapus.** `collect_include_edits` mengembalikan
   `VdlResult`: re-lex gagal, owner tidak ada, atau offset include tidak
   ketemu = error keras dengan file:baris; `ensure_include_resolutions`
   juga tidak lagi me-lex senyap. Shortcut terdeklarasi dicabut dari
   kode. Test regression: R2 (tetap hijau, tidak terkonfirmasi sebagai
   bug).
5. **Walker = kebijakan loader.** `collect_directories` dan
   `stale_folders`: tidak ada skip folder tersembunyi, error `read_dir`
   dipropagasi (bukan `flatten()`), `fs::metadata` mengikuti symlink sama
   seperti `is_dir()` discovery, dan folder symlink hanya dijadwalkan
   bila target kanonikalnya tetap di dalam root (`fsutil::canonical_anchor`,
   bukan perbandingan tekstual). `check_path_moves` juga tidak lagi
   membuang error entry. Test: butir tersembunyi di bawah + unit test
   symlink `cfg(unix)`
   (`plan_does_not_schedule_symlinked_folders_pointing_outside_the_project`;
   tidak dapat dijalankan di Windows, tercakup review kode).
6. **Kegagalan parsial dilaporkan.** `PathMap::apply` mengumpulkan
   operasi selesai; pada kegagalan, error memuat `completed: ...`,
   `failed: <from> -> <to> (<reason>)`, `not attempted: ...`, dan
   pengingat pemulihan manual. Tanpa rollback (sesuai delta). Test:
   `path_map_apply_reports_partial_moves` (move pertama sukses, kedua
   gagal karena tujuan ada). Klaim "atomically" diganti di
   docs/ROADMAP.md dan docs/cli.md dengan perilaku nyata.
7. **Audit diuji langsung.** Helper `verify_path_map_destinations` dan
   `verify_no_old_ids` diekstrak dari cmd_rename; unit test
   `destination_audit_names_the_missing_path` dan
   `old_id_audit_names_any_survivor`. Test e2e
   `rename_v3_leaves_no_entity_under_the_old_ids` diperkuat: stats JSON
   tidak boleh menyebut `attack-vectors` sama sekali (menyapu seluruh
   ID lama, bukan hanya head).
8. **Normalisasi CRLF test v3** seperti v2 (lihat repro 3).
9. **Dokumentasi dibatasi pada yang benar.** docs/cli.md: hanya file head
   yang diganti nama berdasar basename; folder tersembunyi ikut terlihat;
   urutan audit benar (tujuan diverifikasi setelah move sebelum reload).
   AGENTS.md: urutan audit diperbaiki + kalimat splice verification dan
   kegagalan parsial.

## Test

`cargo test` penuh: 333 passed, 0 failed (198 lib, 30 cli, 5 export,
10 graph, 39 project, 28 rename, 19 schema, 1 snapshot, 2 split, 1
doctest lainnya).

Test baru siklus 2:

- `tests/rename_test.rs`:
  - `rename_refuses_new_ids_the_parser_cannot_reimport` (butir 3)
  - `rename_rewrites_first_line_include_after_crlf_opening_brace`
    (butir 4, regression guard; repro tidak terkonfirmasi)
  - `rename_v3_rewrites_sources_inside_hidden_folders_under_a_moved_chain`
    (butir 5)
- `src/rename.rs` (unit):
  - `path_map_apply_reports_partial_moves` (butir 6)
  - `destination_audit_names_the_missing_path` (butir 7b)
  - `old_id_audit_names_any_survivor` (butir 7a)
  - `plan_does_not_schedule_symlinked_folders_pointing_outside_the_project`
    (butir 5, `cfg(unix)`)

Bukti kausal butir 5 (repro gagal duluan secara retroaktif): dengan
skip-dot siklus 1 dipasang kembali sementara di `collect_directories`,
test hidden-folder GAGAL:
```
panicked at tests/rename_test.rs:125:45:
source readable: Os { code: 3, kind: NotFound, ... }
```
(folder `.archive/attack-vectors` tidak dipindah); setelah fix
dipulihkan, test hijau. Catatan jujur: percobaan pertama dengan layout
`.archive` DI BAWAH folder rantai justru lolos pada kode lama (edit
package header berasal dari `doc.packages`, bukan dari walk) — layout
test diperbaiki agar menyentuh gap sebenarnya (folder bernama
`attack-vectors` DI DALAM folder tersembunyi), barulah repro terkonfirmasi.

## Verifikasi siklus 2

- `cargo test` penuh: 333 passed, 0 failed.
- `cargo clippy --tests`: warning pada file tersentuh identik baseline
  (satu warning lama hanya geser nomor baris 465 -> 486).
- fmt: `src/rename.rs` bersih penuh; `tests/rename_test.rs` 1 blok
  (milik baseline); `src/cli/mod.rs` 8 blok (semua pre-existing di luar
  region gue); model/parser/loader tidak berubah dari baseline.
- Shortcut ledger siklus 1 dicabut dari kode (skip senyap dihapus).

Status: DONE
Gate verdict: UNVERIFIED (menunggu `cargo test` penuh, dry-run dan
`--write` di salinan fixture oleh controller, lalu dispatch Echo re-review
append ke echo-review-1.md)
Verdict: sembilan butir delta selesai dengan test per butir; dua dari
tiga temuan statis terkonfirmasi dan diperbaiki, satu tidak terkonfirmasi
dengan bukti percobaan; gate menunggu verifikasi controller dan Echo.

---

# Siklus 3 (2026-12-06): adjudikasi re-review siklus 2

**Siklus:** 3/3 (terakhir). Masukan: Delta 2 di brief + seksi
"Re-review 1" di echo-review-1.md. Dua temuan Important
diadjudikasi controller: refusal descendant quoted/dotted full-ID
DIPERTAHANKAN sebagai keputusan kontrak (plan.md yang diperbarui, bukan
kode), dan cakupan verifikasi splice DITERIMA pada lex + parse per file
(pemeriksaan lintas file tetap milik simulate() dan reload setelah write;
yang dibetulkan adalah klaimnya).

## Perubahan per butir delta

1. **Test e2e refusal descendant full-ID.** Test baru
   `rename_refuses_full_id_descendant_declarations_before_writing`
   menjalankan dua skenario dalam satu test: descendant dideklarasi dengan
   quoted full-ID (`entity "Page" "p.attack-vectors.pinned"`) dan dengan
   ejaan dotted bare-qualified (`Page p.attack-vectors.dotted`). Keduanya
   harus gagal rename sebelum tulis, stderr memuat
   `spelled as a full ID`, dan file head tetap ber-ID lama (tidak ada
   file berubah). Test hijau langsung terhadap kode siklus 2: ini test
   untuk perilaku yang sudah ada dan diadjudikasi, bukan repro baru.
2. **plan.md diperbarui.** Baris risiko "File campuran" kini berisi
   keputusan refusal untuk descendant quoted/dotted full-ID beserta
   alasannya (menjaga ejaan membiarkan ID lama bertahan sampai setelah
   tulis; mengubah ejaan berarti mengubah deklarasi yang lokalnya tidak
   berubah). docs/cli.md sudah konsisten dari siklus 2 (kalimat refusal
   descendant full-ID ada); docs/ROADMAP.md ditambah klausul yang sama.
3. **Koreksi klaim.** report-cadence.md (seksi siklus 2 butir 3) kini
   menyebut hanya lex + parse per file hasil splice, dengan catatan
   koreksi eksplisit; pemeriksaan lintas file disebut milik simulate()
   dan reload ter-validated setelah write. docs/cli.md kalimat verifikasi
   diganti dengan bentuk akurat yang sama ("spliced in memory, then each
   rewritten file is lexed and parsed before the first write; cross-file
   checks run in the simulated post-rename model, and the reloaded
   project is validated again after the write").
4. **Assertion dry-run `as alias`.**
   `rename_rejects_non_local_declarations_and_rewrites_explicit_imports`
   kini menjalankan dry-run lebih dulu dan men-assert baris bentuk utuh:
   `Import: import guide.sections.child-a as target ->
   import guide.sections.child-z as target` sebelum `--write`.
5. **Minor, dikerjakan (sempit).** `RenamePlan::apply` kini melaporkan
   kegagalan tulisan source edit dengan daftar file yang sudah ditulis
   (`written: ...`), file yang gagal, dan yang belum dicoba
   (`not attempted: ...`), pola sama dengan move. Unit test baru
   `apply_reports_sources_written_before_a_failed_write` (file kedua
   disusul sebagai directory agar write gagal lintas-platform tanpa
   permission API). docs/cli.md ikut menyebutnya.

## Sisa yang diakui (tidak diminta Delta 2)

Temuan Minor re-review yang tidak diadjudikasi untuk siklus ini tetap
jadi sisa tercatat: junction Windows tidak terdeteksi
`symlink_metadata().is_symlink()` (butir 4 re-review),
`stale_folders` mengikuti link tanpa guard containment, walker tanpa
guard siklus symlink (perilaku sama dengan loader), dan tiga `continue`
di `collect_include_edits` untuk kondisi bisnis (bukan skip senyap
baru). Tidak ada yang dipaksakan di siklus terakhir.

## Verifikasi siklus 3

- `cargo test` penuh: 335 passed, 0 failed.
- `cargo test --test rename_test`: 29 passed, 0 failed.
- `cargo clippy --tests`: warning file tersentuh identik baseline
  (satu warning lama hanya geser nomor baris; warning coba-coba
  `set_readonly` pada unit test sudah diganti pendekatan directory).
- fmt: `src/rename.rs` bersih penuh; `tests/rename_test.rs` 1 blok
  (pre-existing baseline).

Status: DONE
Gate verdict: UNVERIFIED (menunggu `cargo test` penuh dan E2E di salinan
fixture oleh controller, lalu Echo baru)
Verdict: lima butir Delta 2 selesai (butir 5 minor dikerjakan, bukan
dilewati); kedua temuan Important ditangani sesuai adjudikasi: refusal
dikunci kontrak lewat plan.md + test, klaim splice dikoreksi di report
dan cli.md; gate menunggu verifikasi controller dan Echo.

## CI fix 1

Tanggal: 2026-12-09. Trigger: PR `voidlight-labs/vdl#3` (`9a22a61`) merah di
job `Test (ubuntu-latest)` (run `48199553183`); test
`plan_does_not_schedule_symlinked_folders_pointing_outside_the_project`
gagal karena asersi `moves().is_empty()` terlalu luas. Fixture sengaja
menaruh deklarasi head `p.attack-vectors` di file `attack-vectors.vdl`,
jadi move `attack-vectors.vdl` -> `vessel.vdl` memang dijadwalkan oleh
`head_file_moves` (`plan_path_map`). Analisa controller dicek ulang
terhadap kode dan akurat: skip folder symlink eksternal ada di
`plan_path_map` (containment via `canonical_anchor`), kode produksi tidak
disentuh.

Perubahan (hanya `src/rename.rs`, satu test `#[cfg(unix)]`, asersi
diganti tiga butir sesuai brief):

1. Tidak ada move folder sama sekali (`!m.is_folder` untuk semua move).
2. Tidak ada move yang `from` berada di dalam `.links` (folder symlink
   eksternal beserta isinya tidak boleh terjadwalkan).
3. Tepat satu move tersisa: `root/attack-vectors.vdl` ->
   `root/vessel.vdl`, `is_folder == false` (perbandingan slice penuh
   terhadap `PathMove` yang diharapkan).

Bukti:

- `git diff --stat`: hanya `src/rename.rs`, 24 insertions, 3 deletions
  (file laporan ini menyusul sebagai file kedua yang disebut brief).
- `cargo test --lib rename` (Windows, `feature/rename-v3`, `9a22a61`
  + delta ini): 13 passed, 0 failed. Test CI-1 tidak ikut terkompilasi
  di Windows (`cfg(unix)`), angka ini hanya membuktikan tidak ada
  regresi pada modul rename.
- `rustfmt --check src/rename.rs`: bersih (exit 0).
- Tidak ada lingkungan Linux lokal; bukti perilaku asersi baru menunggu
  CI ubuntu. Verifikasi compile asersi juga tidak mungkin lokal karena
  test hanya dikompilasi di target unix.

Tidak terverifikasi di Windows:

- Kompilasi dan eksekusi test
  `plan_does_not_schedule_symlinked_folders_pointing_outside_the_project`
  dengan asersi baru (menunggu CI ubuntu; kalau `moves` ternyata
  berisi lebih dari satu move atau `from`-nya beda bentuk path,
  asersi slice penuh akan gagal dan menampilkan isi `moves`).

Tidak dilakukan: commit dan push (dilarang brief), perubahan kode
produksi, perubahan test lain.

Status: DONE
Gate verdict: N/A (bukan milik implementasi)

## PATH-1 (2026-12-09): relatifkan path lokal di dokumen

Trigger: brief `docs/plans/rename-v3/brief-cadence-path-cleanup.md`. Semua
path absolut mesin owner di dokumen yang berubah branch ini diganti bentuk
portabel sesuai tabel pemetaan brief; kata lain, angka, putusan, kutipan, dan
urutan tidak diubah.

Konvensi penggantian: path di dalam repo compiler jadi relatif dengan slash
maju; akar repo compiler sendiri ditulis "repo compiler"; master-codex jadi
`voidlight-master-codex/<x>` dan vault jadi `voidlight-codex/<x>`; direktori
temp di luar repo ditulis deskriptif dengan nama direktorinya dipertahankan.

Hasil per dokumen (baris berpola path mesin, sebelum -> sesudah):

| Dokumen | Sebelum | Sesudah |
|---------|---------|---------|
| docs/crates-phase2-design.md | 7 | 0 |
| docs/plans/crates-phase2/brief-cadence-amend1.md | 21 | 0 |
| docs/plans/crates-phase2/brief-cadence-crates-phase2.md | 20 | 0 |
| docs/plans/crates-phase2/brief-echo-amend1.md | 13 | 0 |
| docs/plans/crates-phase2/brief-echo-crates-phase2.md | 12 | 0 |
| docs/plans/crates-phase2/echo-review-amend1.md | 1 | 0 |
| docs/plans/crates-phase2/report-cadence-amend1.md | 23 | 0 |
| docs/plans/crates-phase2/report-cadence.md | 17 | 0 |
| docs/plans/crates-phase2/schema-inventory.md | 3 | 0 |
| docs/plans/rename-v3/brief-cadence-rename-v3.md | 16 | 0 |
| docs/plans/rename-v3/brief-echo-rename-v3.md | 9 | 0 |
| docs/plans/rename-v3/report-cadence.md (file ini) | 2 | 0 |

Total 144 baris di 12 dokumen; setelah edit, grep seluruh pola path mesin di
brief atas semua file `.md` di `git diff origin/main...HEAD --name-only`
mengembalikan nol baris.

Pengecualian yang dipertahankan (keputusan, bukan kelalaian):

- `$TEMP/vdl-consumer-example` pada perintah repro di report amandemen dan
  satu penyebutan di brief amandemen: placeholder shell portabel, bukan path
  mesin; nama direktori tempnya penting untuk mengulang langkah verifikasi.
- `/tmp/vld-baseline` dan `/tmp/repro*` di report arc 1: path temp POSIX
  generik yang di kalimatnya sendiri sudah dibingkai "di luar repo", bukan
  path mesin owner.
- AGENTS.md repo tidak memuat path mesin sama sekali, tidak diubah. Konvensi
  lokasi vault di AGENTS.md global memang menyebut drive lokal owner, tapi
  file itu di luar repo ini dan di luar diff branch.

Bukti tambahan: `git diff --stat` hanya berisi file `.md`; tidak ada
perubahan `src/`, `tests/`, atau `Cargo.*`. `cargo test` tidak perlu
dijalankan karena tidak ada perubahan kode.

Status: DONE
Gate verdict: UNVERIFIED (menunggu cek controller atas grep dan diff stat)

## PATH-2 (2026-12-09): delta perbaikan echo review PATH-1

Siklus: klarifikasi dalam arc yang sama (bukan siklus baru). Pemicu: echo
review PATH-1 dengan gate FAIL, dua Important dan dua Minor. Semua butir
dikerjakan di working tree yang sama, tetap tanpa commit/push/stash.

Perbaikan per butir:

1. Important 1: blok repro di report amandemen tidak lagi memuat baris
   `cd <repo compiler>`; baris itu diganti komentar shell `# jalankan dari
   akar repo compiler` sehingga blok bisa disalin jalan. Cek semua blok
   kode di 12 file: satu-satunya placeholder sudut-sudut di dalam blok
   perintah adalah itu; placeholder lain (`<old> <new>`, `<package>.<name>`,
   `<top-module>`, `<ringkasan>`) ada di prose, kutipan pola grep, atau
   template tabel, bukan di dalam perintah.
2. Important 2: path campuran separator dinormalkan ke slash maju, lebih
   banyak dari sepuluh yang disebut echo: lima baris di brief crates-phase2
   (`src/project/`, `src/codegen/compose.rs`, `src/export/`,
   `tests/fixtures/project/vdl.toml`, `docs/plans/vdl-compiler-dalil-plan.md`),
   tiga di brief amend1 (`src/validator/schema.rs`, `src/project/loader.rs`,
   `src/parser/schema.rs`), empat di brief rename-v3 (`src/model/mod.rs`,
   `src/parser/schema.rs`, `src/cli/mod.rs`, `tests/fixtures/rename-v2/`),
   plus satu kutipan panic `tests/rename_test.rs:125:45` di report arc 1
   yang dinormalkan (kutipan output compiler, disesuaikan bentuk path demi
   portabilitas). Grep backslash atas 12 file sesudahnya hanya menyisakan
   escape string dan regex kutipan (`\r\n`, `\|\|`, `\"`, regex `grep` di
   inventaris), bukan path.
3. Minor 3: tujuh frasa "repo compiler" yang terbelah dua baris digabung ke
   satu baris (brief amend1 satu, brief crates-phase2 dua, brief echo amend1
   satu, brief echo crates-phase2 satu, brief echo rename-v3 satu, report
   arc 1 satu).
4. Minor 4: brief dispatch path-cleanup (untracked, satu-satunya pengecualian
   batas "jangan sentuh brief" yang diberikan) disamarkan: path mesin asli
   di paragraf Alasan, tabel pemetaan, dan catatan AGENTS.md global diganti
   bentuk placeholder (`C:<user-dir>`, `F:<drive>`, `%<appdata-env>%`,
   `<drive>:`, `<gitbash-drive>`, `<wsl-mount>`, dan nama user menjadi
   deskripsi pola). Makna tabel pemetaan tidak berubah. Daftar pola grep di
   brief ditulis ulang sebagai deskripsi pola, sehingga grep pola path
   mesin atas brief juga nol.

Koreksi catatan PATH-1: pengecualian path yang dipertahankan itu TIGA
kelompok, bukan tujuh butir seperti tercantum pada response dispatch PATH-1:
(a) `$TEMP/vdl-consumer-example` pada perintah repro, (b) `/tmp/...` pada
report arc 1, (c) keputusan AGENTS.md. Butir lain di response tersebut
(bentuk output render, penggantian baris `cd`, pemilihan slash maju,
penyebutan `src` dengan separator backslash yang saat itu dibiarkan,
AGENTS.md global) adalah keputusan konvensi penggantian, bukan pengecualian
path yang dipertahankan; daftar yang benar adalah tiga kelompok di seksi
PATH-1 di atas. Dua butir dari keputusan konvensi itu sendiri sudah berubah
di delta ini: baris `cd` diganti komentar shell, dan penyebutan `src`
berseparator backslash kini ikut dinormalkan.

Bukti: `bash -n` atas blok repro yang diperbaiki exit 0; grep backslash
dalam path relatif repo = 0; grep pola path mesin atas 20 file `.md` diff
branch termasuk brief dispatch = 0; `git diff 9672a7d --stat` hanya file
`.md`. `cargo test` tetap tidak perlu dijalankan: tidak ada perubahan kode.

Status: DONE
Gate verdict: UNVERIFIED (menunggu cek ulang controller dan Echo)
