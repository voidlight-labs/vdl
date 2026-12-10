# Echo review 1: crates fase 2 design

**Tanggal:** 2026-12-06
**Snapshot:** `feature/rename-v3`, working tree di atas `c186584`, belum ada commit
**Objek:** `docs/crates-phase2-design.md` (526 baris)
**Status:** DONE_WITH_CONCERNS
**Gate verdict:** FAIL

> Ditulis controller dari respons Echo apa adanya. Echo tidak menjalankan test
> (arc ini tidak mengubah kode).

Dua alasan FAIL: plan acceptance "tidak ada klaim perilaku compiler yang tidak
cocok dengan kode" dilanggar (I1), dan urutan resolusi seksi 4 kontradiksi
dengan contoh consumer seksi 6 (I2, I3). Seksi 6 tanpa opsi bernama juga tidak
memenuhi acceptance plan secara literal (I5).

## Findings

| # | Severity | file:line | Evidence | Alasan |
|---|---|---|---|---|
| I1 | Important | design.md:474-478 | Contoh pakai `cites = "short"` lalu "with `cite_links = true`, cites ... become relative links". `src/codegen/compose.rs:602` cuma membaca link map di `CiteMode::Link`; `:607` Short mengabaikan map. `src/project/manifest.rs:80-81` menyebut "in link cite mode". | Klaim compiler salah. Link map ber-key root target saja (`build.rs:524-536`). F9 (design.md:51) terlalu longgar. |
| I2 | Important | design.md:310-315 vs 460-470 | Step 2: phase 1 "resolve its file-local imports against module entities (F4)". Contoh consumer mengimpor `soul.axiom-zero.*` dan memakai bare `dua-kelas-wujud`. `src/project/loader.rs:213-215` import tak dikenal = error, `:239-240` bare ref tak cocok = error, `:194` validator jalan setelahnya. | Consumer tidak mungkin lolos phase 1 standalone. Tidak dijelaskan apakah nama lintas module ditangguhkan ke phase 2. |
| I3 | Important | design.md:311, 320-330 | Phase 1 mewajibkan satu schema block per module (F1). Step 5 "merge the validated module documents". | Model gabungan membawa N deklarasi tipe. Tidak dijelaskan tipe schema mana yang memvalidasi ref lintas module. Kontestabel, tapi keputusan 2, 3, 4 bergantung pada ini. |
| I4 | Important (argumen) | design.md:166-170, 183-186 | Rekomendasi `axiom` ke `soul`. Di master-codex semua package di bawah `soul.*`. | Cek containment opsi B (:151-153) jadi tautologi untuk axiom. `namespace = "soul.axiom"` sudah memuat semua ID axiom tanpa rename, opsi itu tidak disebut. |
| I5 | Important (argumen) | design.md:413-510, plan.md:52 | Seksi 6 cuma satu cerita. | Plan: "tidak ada yang hanya berisi satu opsi". Contoh menaruh consumer di dalam workspace (:457-458); consumer lintas repo tidak dibahas. |
| I6 | Important (argumen) | design.md:30-31, 78-79, 367-373 | Module standard: minimal satu build target per module. F7 (`manifest.rs:212-226`). `vdl.toml` master-codex: 45 target, nol untuk dalil. | Module dependency-only tidak punya jalur untuk jadi module valid. Disebut sebagai observasi, tidak diselesaikan. |
| M1 | Minor | design.md:444, 466-480 | `axiom/axiom-zero/dua-kelas-wujud.vdl:5` mendeklarasikan `artifact`, bukan `axiom`. | Contoh `based_on [dua-kelas-wujud]` melanggar tipe pada schema nyata. Axiom yang benar: `soul.axiom-zero`. |
| M2 | Minor | design.md:475, 481 | F3: package memberi ID `<package>.<name>`. | Root harus `tazkiyah.journal.tazkiyah-cycle`. |
| M3 | Minor | design.md:425-433 vs 474 | Manifest contoh tidak punya `[[build.markdown]]`. | F7 mewajibkannya. |
| M4 | Minor | design.md:43 | `loader.rs:159-191`. | "zero or several report every location" tidak akurat untuk kasus nol. |
| M5 | Minor | design.md:343 | Siklus di F11 adalah siklus compose antar-entitas (`compose.rs:187`). | Hanya analogi, bukan bukti mekanisme dependency cycle. |
| M6 | Minor | design.md:313-315 | Definisi "canonical" dikutip sebagai decided input. | Definisinya usulan dokumen; tandai sebagai proposal. |
| M7 | Minor | design.md:33, 147, 455 | SKILL.md mengutip empat path yang tidak ada di disk. | Dokumen mengutip SKILL.md tiga kali tanpa caveat stale. |

## Yang dinilai lolos

- Enam decision point lengkap; seksi 1-5 punya opsi bernama.
- Trade-off dua arah dan justifikasi 3-tier ada di enam seksi.
- Fakta compiler F2-F8 dan F10-F17 cocok dengan kode.
- Semver operasional; lima kasus tepi tercakup (:233-250).
- Status proposal konsisten; prinsip yang diputuskan tidak dibuka ulang.
- Gaya: Inggris, nol em dash, nol frasa klise.
- Klaim struktur master-codex yang dicek cocok.

## Tidak bisa diverifikasi

- Kutipan dua file vault (design.md:28, 32): di luar izin baca Echo.
- Sensus penuh package divine-alignment, human-os, dalil.
- Root target `soul.divine-alignment` di `vdl.toml` master-codex.

## Catatan proses

- Echo membaca SKILL.md master-codex, yang tidak ada di daftar izin baca
  brief-nya, karena item "akurasi catatan SKILL.md" tidak bisa dinilai tanpa
  itu. Read-only. Diratifikasi controller setelahnya.
- Echo melaporkan brief implementasi tiga kali gagal dibuka lewat Read, akhirnya
  terbaca lewat glob.

## Rekomendasi Echo

1. Perbaiki contoh output seksi 6 (I1, M1, M2, M3).
2. Tulis di step 2 seksi 4 bahwa nama lintas module ditangguhkan dan diverifikasi
   di step 4, dan sebutkan tipe schema mana yang memeriksa ref lintas module di
   step 5 (I2, I3).
3. Tambahkan opsi bernama di seksi 6 (dalam workspace vs lintas repo),
   `namespace = "soul.axiom"` sebagai alternatif tanpa rename, satu kalimat soal
   module tanpa target, caveat stale SKILL.md (I4-I6, M7).

## Re-review 1 (2026-12-06) - siklus 2

> Ditulis controller dari respons Echo kedua (reviewer fresh) apa adanya.
> Tanpa test (arc ini tidak mengubah kode).

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
12 dari 13 temuan siklus 1 tertutup; siklus 2 meninggalkan dua celah baru.

### Status temuan siklus 1

Tertutup: I1, I3, I4, I5, I6, M1-M7. Sebagian: I2 (deferral ditulis, tetapi
V8/V9 validator belum ditangani, lihat N2).

### Penyimpangan I4 (batas titik)

Penalaran implementer benar. `in_closure` (`src/rename.rs:343-344`) memakai
`id == prefix || id.strip_prefix("{prefix}.")`, dan wildcard di
`resolve_short_name` (`src/model/mod.rs:320-321`) membentuk `{target}.{name}`.
Jadi `soul.axiom` tidak memuat `soul.axiom-zero`. Saran Echo siklus 1 kurang
tepat; koreksi implementer lebih akurat.

### Findings baru

| # | Severity | file:line | Alasan |
|---|---|---|---|
| N1 | Important | design.md:577 vs 659-663, 305-308, 630 | `axiom = "1.2"` dikomentari "lowest available >= 1.2". Requirement tanpa batas atas mengizinkan 2.0.0. Klaim "never a silent render change" hanya benar kalau versi 1.x masih tersedia, dan itu tidak ditulis. Grammar requirement (minimum vs rentang kompatibel) bukan pertanyaan owner. |
| N2 | Important (argumen) | design.md:337-353, 362-367 | Step 2 menjalankan validasi penuh dan hanya menyebut penyimpangan untuk error loader. `validator/schema.rs:425-451` punya V8 (ref ke ID tidak dideklarasikan) dan V9 (tipe target salah). Consumer contoh lolos resolusi nama di phase 1 lalu kena V8. Ref dotted tanpa import tidak termasuk definisi "name". Step 4 tidak menyebut V9. |
| M8 | Minor | design.md:347-349 | Module yang tidak ada tidak mendeklarasikan namespace, jadi namanya error di phase 1, bukan step 3. |
| M9 | Minor | design.md:463 vs 78-81 | "25+ targets across six module directories": target mencakup lima directory; dalil tidak punya target. |
| M10 | Minor | design.md:615-617 | Alasan alias `axiom-zero`: `bare_name` (`parser/schema.rs:486-493`) menolak tanda hubung, bukan karena angka. |
| M11 | Minor | design.md:217-223, 252, 256 | "Add a build target = minor" dan "Move files = patch" tidak terlihat di surface yang didefinisikan seksi itu. |
| M12 | Minor | design.md:417-421, 520-523 | Dua rekomendasi sub-seksi tidak punya blok 3-tier. Deviasi sadar, dilaporkan implementer di report-cadence.md:204. |
| M13 | Minor | design.md:521-522 | "the exception the owner already accepted de facto for dalil" membaca penerimaan owner sebagai fakta. |

### Tidak bisa diverifikasi

Kutipan dua file vault (di luar izin baca Echo); konvensi output
`vdl/dist/soul/<module>/<doc>.md` sebagai kutipan module standard.

### Rekomendasi Echo

1. N1: tulis grammar requirement di seksi 4 dan tambahkan sebagai pertanyaan
   owner.
2. N2: di step 2 sebut V8 dan V9 ikut ditangguhkan untuk ID deferred,
   termasuk ref dotted; di step 4 sebut V9 diperiksa terhadap entitas dependency.
3. M8-M11: satu kalimat per baris.

## Re-review 2 (2026-12-06) - siklus 3/3

> Ditulis controller dari respons Echo ketiga (reviewer fresh) apa adanya.
> Tanpa test (arc tanpa kode).

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Dua temuan Important baru di materi siklus 3. K1 membuat contoh consumer
seksi 6 tetap tidak bisa lolos phase 1 walau V8/V9 ditangguhkan. K2 adalah
kalimat mekanisme di sub-seksi grammar yang bertentangan dengan aturan seleksi
di seksi yang sama.

### Status temuan siklus 2

| Temuan | Status | Bukti |
|---|---|---|
| N1 | Sebagian | Sub-seksi grammar ada (design.md:443-477), komentar manifest (:643) dan paragraf major bump (:729-737) konsisten dengan caret. Mekanisme yang ditulis sebagai alasan rekomendasinya salah (K2). |
| N2 | Tertutup untuk V8/V9 | design.md:352-359 cocok dengan `check_references` (`src/validator/schema.rs:426`, V8 di `:445`, V9 di `:453`). Celah sejenis di level tipe tidak tercakup (K1). |
| M8 | Tertutup | design.md:349-352 |
| M9 | Tertutup | design.md:519-521; 45 target di lima direktori, nol untuk dalil |
| M10 | Tertutup untuk dalil, sebagian untuk axiom | design.md:681-688; lihat K5 |
| M11 | Tertutup | design.md:254, 258 |
| M12 | Tertutup | blok 3-tier di :436-441 dan :577-581 |
| M13 | Tertutup di teks dokumen | design.md:37-42, 581-587, 595-596; kutipan vault tidak dicek Echo |

### Findings siklus 3

| # | Severity | file:line | Alasan |
|---|---|---|---|
| K1 | Important | design.md:352-359, 383-390, 410-413, 628-669 | Deferral hanya menyebut V8 dan V9. `collect_schema_errors` (`src/validator/schema.rs:38-45`) juga menjalankan V13 di `check_type_declarations` (`:225-236`) dan cek tipe target compose (`:237-241`). Tipe `axiom` dan `revelation` dideklarasikan di `schema.vdl` root; `based_on` adalah `ref "axiom"`. Consumer contoh punya schema block sendiri dengan field `ref "axiom"`, tetapi tipe `axiom` dimiliki module axiom: phase 1 standalone kena V13. Kalau consumer mendeklarasikan `axiom` sendiri, itu duplikat yang dilarang Option A merged-model. |
| K2 | Important | design.md:447-454, 734-736 vs :371-372 | Step 3: "select the lowest available version satisfying all requirements". Dengan minimum-only `>= 1.0` dan versi {1.0.0, 2.0.0}, yang terpilih 1.0.0. Dua kalimat menyatakan resolver "may select it while 1.x is still available": mustahil di bawah lowest-first. "Automatic forward flow onto newer patches and minors" (:448) juga salah. Skenario yang benar: consumer lain meminta `>= 2.0`, atau 1.x tidak ada di sumber versi. Rekomendasi B tetap masuk akal lewat skenario itu. |
| K3 | Minor | design.md:378-382 vs :383 | Step 4 menyebut V9 dinilai "in the merged model"; model gabungan baru dibuat di step 5. V9 cukup memakai `type_name` entity dependency. |
| K4 | Minor | design.md:353-355 | `check_references` punya lengan ketiga: target inline tanpa body (`src/validator/schema.rs:460-475`). Untuk ID deferred terhalang V8 dulu. |
| K5 | Minor | design.md:684-688 | `import soul.axiom-zero` tanpa alias sudah memberi bare name `axiom-zero` (`src/model/mod.rs:302-305`). Alasan axiom menjawab bentuk wildcard saja. |
| K6 | Minor | design.md:331 vs :479-487 | Blok 3-tier rekomendasi utama seksi 4 terpisah dari "Recommendation: Option A" oleh sub-seksi grammar. |

### Penilaian lain

- Tidak ada klaim compiler baru yang salah di siklus 3.
- Catatan `bare_name` implementer benar: parser itu untuk nama field
  (`src/parser/schema.rs:497-499`, `:516`); alias di parser adalah
  `name.word()` (`:202-207`).
- Enam butir "Decisions requested" (:741-762) cocok dengan isi seksi dan tetap
  berbentuk pertanyaan.
- Tidak bisa diverifikasi Echo: kutipan dua file vault; sensus package
  `dalil/` hadith terhadap namespace `soul.revelation`.

### Rekomendasi Echo (kalau ada siklus berikutnya)

1. K2: ganti dua kalimat "while 1.x is still available" (:450-451, :735)
   dengan skenario yang benar; hapus klaim forward flow di :448.
2. K1: di step 2 tulis deklarasi tipe dari dependency (V13 dan cek tipe
   target compose) ikut ditangguhkan untuk nama tipe milik module lain; di
   step 5 tulis ceknya jalan terhadap union schema. Tambah pertanyaan owner:
   apakah type dependency lintas module diizinkan di phase 1.
3. K3, K5, K6: pindahkan V9 ke step 4 memakai `type_name`; satu kalimat
   non-wildcard import sudah memberi bare name; pindahkan blok 3-tier :479-487
   ke bawah :333.

## Re-review 3 (2026-12-06) - siklus 4/4 (exception owner)

> Ditulis controller dari respons Echo keempat (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
K1 sampai K6 tertutup dan contoh seksi 6 bisa jalan dengan aturan yang
ditulis. Satu celah baru sekelas K1 tetap ada: cek body `include` di validator
tidak masuk daftar deferral.

### Status temuan siklus 3

K1 sampai K6: semua tertutup. Bukti: design.md:368-388, :413-416, :473-482,
:763-774, :398-405, :678, :701-706, :331-341; cocok dengan
`src/validator/schema.rs:38-47, 223-240, 452, 460-474` dan
`src/model/mod.rs:304-306`.

### Findings siklus 4

| # | Severity | file:line | Alasan |
|---|---|---|---|
| L1 | Important (argumen) | design.md:360-379, 413-416 vs `src/validator/schema.rs:111-139` | `check_body_includes` ikut jalan dari `collect_schema_errors` (:43). Nama `include` di body diselesaikan lewat `resolve_include_candidates` (`src/model/mod.rs:289-299`). Import eksplisit mengembalikan targetnya tanpa cek `exists` (:304-308), lalu `doc.instance(id)` `None` menghasilkan error "references missing entity" (:125). Step 2 hanya mendaftar V8, V9, V13, compose target, dan lengan inline. Consumer yang menulis `include axiom-zero` di body field compose kena error di phase 1 dan tidak pernah diverifikasi ulang. Contoh tidak terkena karena tidak memakai include. |
| M14 | Minor | design.md:413-416 vs `schema.rs:287-324` | `check_composition_targets` `continue` kalau tipe target asing belum dideklarasikan. Step 5 menulis "V13 and the compose-target check" tanpa nama fungsi. |
| M15 | Minor | design.md:6-8 | Header Basis: "Arc 1 rename v3 uncommitted". Sudah stale (Arc 1 ada di `726a87b`). |
| M16 | Minor | design.md:706-707 | "`33`, not a usable bare name" tidak merujuk path kode. Tidak terverifikasi Echo, bukan salah. |

### Tidak bisa diverifikasi

- Delta 3 terhadap snapshot 778 baris: dokumen untracked, tidak ada diff.
- Kutipan dua file vault (di luar izin baca Echo).

### Perbaikan termurah kalau owner mau menutup sisa

1. L1: satu kalimat di step 2 bahwa `check_body_includes` ikut ditangguhkan
   untuk nama deferred, dan satu kalimat di step 4 atau 5 soal cek tipenya.
2. M14: tulis `check_composition_targets` eksplisit di step 5.
3. M15: ganti "uncommitted" di header Basis jadi commit `726a87b`.
