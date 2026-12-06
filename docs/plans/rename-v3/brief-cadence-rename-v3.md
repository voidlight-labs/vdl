Konteks: arc 1 (rename v3), repo C:\Users\khayren\voidlight\vld-compiler, plan
C:\Users\khayren\voidlight\vld-compiler\docs\plans\rename-v3\plan.md.
Brief ini dikirim ke Cadence; path file:
C:\Users\khayren\voidlight\vld-compiler\docs\plans\rename-v3\brief-cadence-rename-v3.md.
Siklus awal: 1/3.

Approved scope dan required targets: implementasi rename v3 di
src/rename.rs, span package di src/parser/schema.rs + src/model/mod.rs,
pelaporan di src/cli/mod.rs (cmd_rename dan arm dispatch), test di
tests/rename_test.rs + tests/fixtures/rename-v3/, dokumentasi di docs/cli.md,
docs/ROADMAP.md, AGENTS.md. Isi teknis dan acceptance = plan di atas.
Catatan untuk implementer: kalau kamu menerima brief ini, scope-nya sudah
disetujui controller; jangan minta aktivasi ulang.

Forbidden actions: commit, push, branch, atau operasi git yang mengubah state;
dependency crate baru; file di luar scope di atas; perubahan perilaku di luar
cmd_rename; menyentuh repo lain (termasuk F:\voidlight-master-codex, sedang
dipegang sesi lain); membaca .env; spawn agent; reformat seluruh file
(rustfmt hanya untuk file yang kamu sentuh, dan hanya pada baris yang kamu
ubah kalau file itu sudah tidak lolos fmt di baseline).

Baca dulu:
1. C:\Users\khayren\voidlight\vld-compiler\AGENTS.md
2. C:\Users\khayren\voidlight\vld-compiler\docs\plans\rename-v3\plan.md
3. C:\Users\khayren\voidlight\vld-compiler\src\rename.rs (versi main, 969 baris)
4. C:\Users\khayren\voidlight\vld-compiler\tests\rename_test.rs (17 test v2,
   semuanya harus tetap hijau)
5. C:\Users\khayren\voidlight\vld-compiler\src\model\mod.rs (resolve_short_name,
   resolve_include_candidates, Instance, ImportDecl)
6. C:\Users\khayren\voidlight\vld-compiler\src\parser\schema.rs (split_package,
   ref_spans, baris sekitar 443-461 dan 511)
7. C:\Users\khayren\voidlight\vld-compiler\src\cli\mod.rs (cmd_rename)
8. C:\Users\khayren\voidlight\vld-compiler\src\fsutil.rs dan src/project/build.rs
   (pola guarded write; jangan bikin implementasi identitas path kedua)
9. C:\Users\khayren\voidlight\vld-compiler\tests\fixtures\rename-v2\ (bentuk
   fixture dan helper test yang sudah ada)

Izin akses: hanya file di atas dan file di scope. Repo lain, vault, dan Brand
Kit tidak diizinkan. Bentuk layout master-codex yang perlu ditiru sudah
ditulis di langkah 1, tidak perlu membuka repo itu.

Koordinasi: tidak ada writer lain di repo ini. Sesi lain memegang
F:\voidlight-master-codex (konversi includes ke bare name); itu bukan urusan
arc ini dan tidak boleh disentuh. Worktree:
C:\Users\khayren\voidlight\vld-compiler, branch feature/rename-v3 (dari
origin/main c186584), disiapkan controller sebelum dispatch.

Reuse targets (rung sudah diputuskan, jangan naik ke dependency baru):
- src/model/mod.rs: resolve_short_name, resolve_include_candidates,
  body_include_directives. Semua pemeriksaan resolusi wajib lewat ini.
- src/rename.rs: local_id, declaration_spelling, include_replacement,
  include_argument_offset, raw_line_offsets, ensure_declaration_remains_local,
  predict_order_shifts, collect_include_edits, map_path_through_folders.
  Ubah yang ada, jangan duplikasi.
- src/fsutil.rs: identitas path kalau perlu perbandingan path.
- Stdlib saja (std::fs, std::path).

Deliverables dan acceptance: rename v3 sesuai plan. Satu `vdl rename OLD NEW`
memetakan OLD + seluruh descendant secara atomik: deklarasi, semua referensi
(bentuk dipertahankan), include directive, package header descendant, import
(explicit dan wildcard), dan file/folder lewat PathMap terpusat. Dry-run
informatif, validate hijau setelah `--write`.

Langkah kerja (urut; satu langkah = satu hasil yang bisa dicek):
1. Fixture tests/fixtures/rename-v3/. Harus memuat: schema.vdl;
   divine-alignment/threat-model/threat-model.vdl (package
   soul.alignment.threat-model, `import soul.alignment.threat-model.attack-vectors.*`,
   `includes [attack-vectors]`); divine-alignment/threat-model/attack-vectors.vdl
   (package soul.alignment.threat-model, deklarasi `artifact attack-vectors`,
   `passages [...]` campuran bare refs dan `prose { ... }`); folder
   divine-alignment/threat-model/attack-vectors/ berisi
   signal-attribution-protocol.vdl + .passages.vdl dan jin-sihir-attack.vdl +
   .passages.vdl (package soul.alignment.threat-model.attack-vectors); satu file
   luar (mis. axiom/axiom-zero.vdl) yang mereferensi child dengan quoted
   full-ID. Nama type dan field di schema bebas, asal bukan kosakata
   domain yang di-trip test schema. Acceptance: `vdl validate` fixture hijau
   sebelum perubahan apa pun.
2. Test gagal duluan untuk closure (Gap A dan C). Di tests/rename_test.rs,
   tambahkan test yang mem-rename attack-vectors ke misalnya attack-surface
   dan menuntut: header package kedua file anak berubah; wildcard import di
   threat-model.vdl berubah; bare refs di passages container tidak berubah
   teksnya tapi tetap menyelesaikan ke child; quoted full-ID di file luar
   berubah ke full-ID baru; folder attack-vectors dan file attack-vectors.vdl
   pindah; validate hijau setelah `--write`. Acceptance: test gagal di
   baseline dengan alasan yang jelas, catat outputnya ke report.
3. Closure dan mapping di src/rename.rs: closure(old) dan map_id(id), batas
   titik. Tambah test unit untuk batas prefix (`a.b` tidak menyenggol `a.b2`)
   dan untuk ID yang berawalan tapi bukan anak. Acceptance: test unit hijau.
4. Span package. Tambah span header package ke model (pola id_span) dan isi
   di parser. Acceptance: guard test renaming_types_needs_no_rust_change
   tetap hijau; tidak ada field/kosakata domain di src/.
5. Simulate lengkap: map ID, refs, inline refs, include, package, dan target
   import lewat map_id. Guard baru: setiap ID hasil mapping tidak menabrak
   entity di luar closure (case-insensitive); bare ref ke anggota closure
   harus menyelesaikan ke target yang sama di model simulasi, kalau tidak
   refuse dengan file:baris dan saran (tambah import atau pakai quoted).
   Ganti refusal "explicit import must be updated manually" jadi rewrite.
   Acceptance: test langkah 2 lolos sampai tahap edit; tambah test untuk
   refusal bare ref yang benar-benar tidak bisa dipertahankan.
6. Edit baru: EditKind::Package dan EditKind::Import. Declaration tetap
   hanya untuk head. Refs dan include hanya dibuat kalau map_id(id) != id.
   Acceptance: test langkah 2 hijau.
7. Gap B, repro duluan. Tulis hipotesis dan test yang gagal untuk H1, H2, H3
   di plan sebelum menyentuh kode path. Hipotesis yang tidak reproduksi
   dicatat di report sebagai "tidak terkonfirmasi", jangan direkayasa.
   Acceptance: minimal satu test gagal dengan alasan nyata, atau laporan
   tertulis bahwa ketiganya tidak reproduksi (status DONE_WITH_CONCERNS).
8. PathMap terpusat: satu struktur yang memuat semua move (from, to) dan
   fungsi resolve(path) yang merapkan ancestor secara transitif. apply()
   hanya membaca dari PathMap, folder dangkal dulu lalu file, sumber hilang
   atau tujuan sudah ada = error keras dengan path. Cakupan pemindaian folder:
   seluruh tree di bawah project root, bukan hanya parent chain dan satu
   sibling. Acceptance: test Gap B hijau; test v2
   rename_moves_a_container_sibling_folder_with_its_source_file,
   rename_maps_sibling_container_through_matching_ancestor tetap hijau.
9. Audit setelah apply di cmd_rename: setiap tujuan PathMap ada di disk;
   folder bernama segmen lama yang tidak dipetakan = warning; setelah reload
   tidak ada entity ber-ID lama. Acceptance: test untuk masing-masing
   (tujuan hilang = error; folder stale = warning tercetak; ID lama = nol).
10. Dry-run: pertahankan output detail per edit yang sudah ada di v2.
    Tambahkan tabel pemetaan ID (lama -> baru, jumlah entity) dan total per
    kategori. Acceptance: test yang mencari tabel pemetaan di stdout dan
    memastikan tanpa --write tidak ada file berubah.
11. Dokumentasi: docs/cli.md (bagian rename), docs/ROADMAP.md (entri rename
    v3), AGENTS.md (baris rename.rs dan src/rename di pohon, plus aturan
    "rename = prefix-closure" di Key Design Decisions). Acceptance: tidak ada
    klaim di dokumen yang tidak didukung test.
12. Report: tulis C:\Users\khayren\voidlight\vld-compiler\docs\plans\rename-v3\report-cadence.md
    berisi ringkasan perubahan, daftar test baru, hasil repro Gap B, dan bukti
    verifikasi.

Verifikasi:
- implementer: `cargo test --test rename_test` tiap selesai langkah yang
  menyentuh rename; `cargo test` penuh di akhir; `cargo clippy --tests` dan
  catat warning hanya untuk file yang disentuh (warning baseline di file lain
  dilaporkan apa adanya, tidak diperbaiki); `cargo fmt --check` hanya untuk
  file yang disentuh.
- controller: setelah handoff, jalankan `cargo test` penuh sekali lagi dan
  dry-run rename v3 terhadap salinan fixture, lalu dispatch Echo.

Evidence: ringkasan output tiap perintah (jumlah test, lulus/gagal), daftar
test baru dengan nama, output repro Gap B sebelum dan sesudah, daftar file
berubah. Jangan klaim hijau tanpa output.

Decision owner / handoff: controller memutuskan gate; owner memutuskan
persetujuan desain di plan. Laporkan file berubah, hasil test, temuan Gap B
yang tidak reproduksi, shortcut, dan blocker. Kalau langkah 7 tidak
mereproduksi gap sama sekali, lanjutkan langkah 8 dengan alasan di report,
jangan berhenti.

Report:
Status: DONE / DONE_WITH_CONCERNS / NEEDS_CONTEXT / BLOCKED
Gate verdict: PASS / FAIL / UNVERIFIED
| SHA | perubahan | file | test/evidence |
| N/A atau <sha> | <ringkasan> | <absolute paths> | <perintah + hasil atau N/A> |
Branch/worktree: feature/rename-v3
Shortcut: <daftar `shortcut:` (file:line, apa yang dilewati, pemicu revisit)
  atau `tidak ada`
Decision owner / handoff: controller, <temuan atau blocker>
Verdict: <satu baris; UNVERIFIED bukan PASS>

## Delta 1 (2026-12-06) - temuan gate review siklus 1
Siklus: 2/3
Pemicu: batch temuan atas snapshot working tree feature/rename-v3 di atas
c186584 (belum ada commit).
Exception 4/4: N/A.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: docs/plans/rename-v3/echo-review-1.md (satu file, semua severity).
Tiga temuan di sana jejak statis, belum pernah dijalankan: kasus `import text
as target`, offset include pada body yang dibuka `{` lalu CRLF, dan portabilitas
CRLF test v3. Untuk ketiganya: repro gagal duluan. Kalau tidak reproduksi,
catat sebagai tidak terkonfirmasi dengan bukti percobaan, jangan direkayasa,
dan jangan hapus perbaikan struktural yang tetap diminta di bawah.

Ratifikasi controller: perubahan di src/project/loader.rs (span package dan
span import target lintas file) resmi masuk scope. Itu konsekuensi langkah 4
yang belum tercantum di daftar file awal. Tidak ada perubahan semantik load
selain membawa metadata itu.

Yang berubah (dikerjakan berurutan, satu batch, lalu handoff):
1. Deklarasi hanya untuk head (langkah 6). Tidak ada edit tanpa perubahan
   teks; descendant dengan ejaan dotted atau quoted mempertahankan ejaannya
   apa adanya. Perbaiki test yang mengunci pelanggaran (sekitar
   tests/rename_test.rs:1133) dan total kategori di dry-run jadi benar.
2. Dry-run: baris Import dicetak sebagai deklarasi lengkap (dengan `*` atau
   `as alias`), bukan splice dengan titik menggantung.
3. Verifikasi sumber hasil splice SEBELUM tulisan pertama: terapkan semua edit
   secara in-memory, lalu lex dan parse tiap file hasil dengan parser yang
   sama, dan muat ulang model dari teks hasil itu. Kegagalan parse apa pun =
   error sebelum menulis, dengan file:baris. Ini menggantikan andalan pada
   pemeriksaan nama lewat `word()`. Kasus `import text as target` harus jadi
   test.
4. Skip senyap di collect_include_edits dihapus: re-lex gagal atau offset
   include tidak ketemu saat edit memang diharapkan = error keras dengan
   file:baris. Shortcut terdeklarasi di jalur ini dicabut. Tambah test untuk
   body compose dengan include yang harus dipetakan dibuka `{` lalu CRLF
   (lone CRLF dan CRLF keduanya) bila repro memang gagal.
5. Kebijakan pemindaian path dan audit disamakan dengan discovery loader:
   tidak ada folder yang dimasuki loader tetapi dilewati planner atau audit.
   Walk tidak boleh membuang error (`flatten()` pada read_dir, `is_dir()` yang
   mengikuti link tanpa cek identitas dan containment); pakai helper identitas
   di src/fsutil.rs untuk symlink/junction, jangan perbandingan tekstual.
   Test: folder tersembunyi berisi source di bawah folder yang dipindah.
6. Kegagalan di tengah apply dilaporkan eksplisit: daftar operasi yang sudah
   berhasil, yang gagal, dan yang belum jalan, plus path yang perlu dipulihkan.
   Rollback penuh BUKAN scope siklus ini. Klaim "atomically" di
   docs/ROADMAP.md dan docs/cli.md diganti dengan deskripsi perilaku nyata
   (semua edit direncanakan dan diverifikasi dulu; kegagalan I/O saat move
   dilaporkan sebagai kegagalan parsial). Test: kegagalan setelah sebagian
   move berhasil.
7. Test audit: (a) re-plan memastikan seluruh ID lama hilang, bukan hanya
   head; (b) tujuan hilang setelah apply memicu error; keduanya langsung
   diuji.
8. Test v3: normalisasi CRLF yang sama dengan yang dipakai test v2, supaya
   assertion header tidak bergantung pada eol checkout.
9. Dokumentasi dibatasi pada yang benar-benar dilakukan: hanya file head
   yang namanya cocok diganti nama; audit tujuan dijalankan sebelum reload
   (perbaiki urutan yang dinyatakan di AGENTS.md).

Verifikasi tambahan:
- implementer: `cargo test` penuh, `cargo test --test rename_test`, clippy dan
  fmt hanya untuk file yang disentuh; tabel Report mencantumkan test baru per
  butir di atas dan hasil repro ketiga temuan statis.
- controller: `cargo test` penuh, dry-run dan `--write` di salinan fixture,
  lalu dispatch Echo baru (re-review append ke echo-review-1.md).

## Delta 2 (2026-12-06) - adjudikasi re-review siklus 2
Siklus: 3/3
Pemicu: batch temuan re-review atas working tree feature/rename-v3 di atas
c186584 (snapshot setelah Delta 1).
Exception 4/4: N/A.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 1" di docs/plans/rename-v3/echo-review-1.md.
Adjudikasi controller atas dua temuan Important:
- Descendant quoted/dotted full-ID: REFUSE dipertahankan sebagai keputusan
  kontrak (menjaga ejaan akan membiarkan ID lama bertahan sampai setelah
  tulis). Plan diperbarui, bukan kode-nya.
- Verifikasi splice: kontrak diterima pada cakupan lex + parse per file;
  pemeriksaan lintas file tetap milik simulate() dan reload setelah write.
  Membangun model dari teks splice BUKAN scope. Yang harus dibetulkan adalah
  klaimnya.

Yang berubah (satu batch kecil, tanpa perubahan perilaku lain):
1. Test e2e: descendant yang dideklarasi dengan quoted full-ID di-refuse sebelum
   tulis dengan pesan actionable, dan tidak ada file berubah. Sama untuk ejaan
   dotted.
2. docs/plans/rename-v3/plan.md: baris risiko "file campuran" diperbarui jadi
   keputusan refusal untuk descendant quoted/dotted full-ID, dengan alasannya.
   docs/cli.md dan docs/ROADMAP.md konsisten.
3. Koreksi klaim: report-cadence.md (sekitar 261-266) dan docs/cli.md:170-171
   hanya menyebut lex dan parse per file hasil splice, plus validate di model
   simulasi dan reload setelah write. Hapus kalimat "model dimuat ulang dari
   teks hasil".
4. Assertion dry-run untuk baris `import ... as alias` (bentuk utuh,
   alias tetap).
5. Minor, boleh dikerjakan kalau sempit: laporan kegagalan parsial untuk
   tulisan source edit (daftar file yang sudah ditulis). Kalau tidak sempit,
   catat sebagai sisa di report, jangan dipaksakan.

Verifikasi tambahan:
- implementer: `cargo test` penuh dan `cargo test --test rename_test`.
- controller: `cargo test` penuh dan E2E di salinan fixture, lalu Echo baru.
