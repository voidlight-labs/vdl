# Echo review: amendment 1

**Tanggal:** 2026-12-06
**Snapshot:** `feature/rename-v3` di atas `726a87b`; artefak arc belum ter-commit
**Objek:** `docs/crates-phase2-design.md` (838 baris),
`docs/plans/crates-phase2/schema-inventory.md`, `report-cadence-amend1.md`
**Status:** DONE_WITH_CONCERNS
**Gate verdict:** FAIL

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya. Tanpa test
> (arc tanpa kode).

## Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| E1 | Important | schema-inventory.md:156-160; design.md:476-478, 716-718 | `schema.vdl`: `framework` me-ref `axiom`, `revelation`, `artifact`; type `axiom` me-ref revelation, synthesis, analogy, audit_note, artifact; artifact, synthesis, analogy me-ref revelation; revelation me-ref audit_note. V13 jalan tanpa instance (`src/validator/schema.rs:225-234`). Klaim "graf asiklik, shared satu-satunya root" hanya benar untuk tepi pemakaian instance. Dengan pemilik usulan, deklarasi schema memaksa tepi shared ke axiom (framework.based_on, opening_axioms) dan shared ke dalil (grounded_in, cites), sementara arah baliknya sudah ada: siklus. |
| E2 | Important | design.md:386-390, 449, 454-462, 482-487 | Step 3 "combine them with everything loaded so far"; tidak ada aturan untuk module saudara. B melihat A hanya kalau A kebetulan divalidasi lebih dulu. B bisa lolos memakai entity A tanpa mendeklarasinya, lalu gagal di uji A.4. Temuan controller terkonfirmasi. |
| E3 | Important (argumen) | design.md:388-395 | `resolve_import_references` (`src/project/loader.rs:205-246`) mengulang resolusi semua entity; bare ref yang sudah diselesaikan menyimpan ID penuh, dan `resolve_short_name` atas ID bertitik dengan package terisi menghasilkan kosong (`src/model/mod.rs:324`), sehingga `loader.rs:239` error. "Exactly as today's load_schema_project" tidak bisa dipanggil berulang atas dokumen yang membesar tanpa error palsu. Validator juga mengulang seluruh union tiap langkah. Pembacaan kode, bukan hasil eksekusi. |
| E4 | Important (argumen) | design.md:550, 531 vs :374-375 | "the decided manifest-per-module principle" padahal manifest per module adalah proposal. Melanggar acceptance "hanya A sampai D yang berlabel disetujui". |
| M1 | Minor | design.md:113, 528 | "25+ targets"; hitung ulang 45. |
| M2 | Minor | design.md:652-654, 713-719 | Contoh menyatakan walk lolos dengan shared "omitted", padahal tanpa shared axiom dan dalil kena V1; manifest contoh tidak mendeklarasikan shared. |
| M3 | Minor | schema-inventory.md:112-113, 117-118 | Import axiom dan universal-inversion ke dalil mencakup juga `soul.revelation.hadith.*`. |
| M4 | Minor | design.md:116 | "one entity per file": sisa kalimat lama; satu passages file memuat beberapa entity. |
| M5 | Minor | design.md:449 | Bare ref ke entity yang tidak ada: error di `loader.rs:239` sebelum validator; V8 hanya untuk ID bertitik atau berkutip. |

## Penilaian alternatif "union = module + closure dependency transitif"

- Menutup E2: verdict tiap module hanya bergantung closure-nya, sama dengan
  himpunan di uji A.4.
- Biaya: validasi sekali per module, dependency diperiksa berulang. Wajar di
  skala 369 file.
- Yang harus ditulis: A.3 (dua module mendeklarasikan type sama) dan V2
  antar dua saudara tidak pernah masuk satu closure, jadi butuh satu
  validasi tambahan atas union penuh.
- Alternatif ketiga: load semuanya, validasi sekali atas union penuh; urutan
  topologis kehilangan peran dan atribusi module yang gagal hilang.
- E3 tetap harus dijawab di semua opsi.

## Yang dinilai lolos

- Tidak ada mekanisme deferral aktif; tidak ada resolver versi sebagai v1;
  L1 dan M14 dari review sebelumnya benar-benar hilang.
- Daftar fungsi `collect_schema_errors` di report lengkap dan cocok dengan
  `schema.rs:38-47`.
- F1, F2, F18 cocok kode. Header Basis menyebut `726a87b`; nol "uncommitted";
  nol em dash.
- Usulan split: satu pemilik per type, tujuh type tercakup.
- "riya-checker tidak butuh dalil" terverifikasi di level entity:
  `grep revelation` di `riya-checker/` = 0.
- "dalil tidak bebas-dependensi" terverifikasi di level entity: 87 dari 87
  file dalil memuat `revelation` dan `audit_note`, tanpa import.

## Angka inventaris yang diulang Echo

Semua cocok dengan inventaris. 369 file (axiom 27, dalil 87,
divine-alignment 185, human-os 39, riya-checker 13, universal-inversion 17,
schema.vdl 1); 7 type, 40 field. Instance: revelation 127 file/147 instance,
synthesis 85/116, analogy 29/32, audit_note 91, artifact 183, framework 4,
axiom 1. 45 target markdown.

## Tidak bisa diverifikasi

- Kutipan dua file vault dan SKILL.md (di luar izin baca Echo).
- Klaim tiap import axiom ke dalil ada di passages file.
- Item `passages` menunjuk ke sibling passages file: hanya dua spot check
  implementer.

## Re-review 1 (2026-12-06) - siklus 2

> Ditulis controller dari respons Echo kedua (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Dua temuan Important bertanda argumen (R1, R2); sisanya Minor.

### Status temuan siklus 1

E1-E4 tertutup. M1, M4, M5 tertutup. M2 sebagian (sisa = R2). M3 sebagian
(sisa = R3). L1 dan M14 dari arc sebelumnya benar-benar hilang: grep
`deferr|suspend` hanya mengenai kalimat penolakan atau riwayat.

### Findings siklus 2

| # | Severity | file:line | Alasan |
|---|---|---|---|
| R1 | Important (argumen) | schema-inventory.md:247-262 | Langkah 1 migrasi memindahkan `revelation` + `audit_note` ke dalil; root masih memegang lima type lain sampai langkah 4. Klaim "validate hijau di akhir tiap langkah" tidak tertunjang: root tidak punya module pemilik dan manifest, padahal A.1 dan A.4 mewajibkan pemilik dan deklarasi. Tanpa pemilik root, tiap instance `artifact` dan `framework` kena V1 dan tiap type root kena V13 di closure module konten. Compiler hari ini menolak dua schema block (F1), jadi urutan ini belum bisa dijalankan. |
| R2 | Important (argumen) | design.md:680, 765-767 vs :714 | Contoh consumer: "its own schema block" dan "its schema declares based_on ... grounded_in", padahal field itu milik type `framework` yang pemiliknya tepat satu. Kalau schema consumer mendeklarasikannya, dia Redeclare `framework` (V3) atau mendeklarasi type yang tidak dipakai. |
| R3 | Minor | schema-inventory.md:117; report:238 | Hadith divine-alignment: 12 file, 38 baris import. Tertulis "38 files". |
| R4 | Minor | schema-inventory.md:263-264 | "five content modules"; seharusnya empat. |
| R5 | Minor | schema-inventory.md:66-68 | human-os: `framework` tidak punya `cites`; yang dipakai `grounded_in` dan `includes`. |
| R6 | Minor | schema-inventory.md:150-152; design.md:843-846 | Urutan dan daftar dependensi tidak konsisten; dalil tidak depend ke siapa pun. |
| R7 | Minor | schema-inventory.md:258-262 | Opsi (i) menaruh `framework` di module axiom yang sudah punya satu schema block; aturan satu block per module tidak disebut. |
| R8 | Minor | design.md:415; report:135, 237 | Rentang `resolve_short_name` dikutip 301-321; cabang `package.is_none()` di :324-326. |

### Yang dinilai lolos

- Step 3 akurat dan bebas urutan; klaim re-resolusi cocok dengan
  `loader.rs:229-240` dan `model/mod.rs:314-319`.
- Step 4 akurat: V2 di `check_instances` (`schema.rs:326-341`), V3 di
  `check_type_declarations` (`:166-171`). V3 hari ini tidak membawa lokasi
  deklarasi pertama: "mirroring V2" adalah perubahan kode yang akan datang.
- Graf type cocok dengan `schema.vdl` (40 field). Graf module asiklik untuk
  (i) dan (ii).
- Opsi (b) dan konfirmasi human-os berlabel diputuskan; pemilik `framework`
  dan nama module menengah tetap terbuka.
- Semua angka inventaris yang diulang cocok kecuali R3.

## Re-review 2 (2026-12-07) - siklus 3/3

> Ditulis controller dari respons Echo ketiga (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Satu temuan Important (argumen) di urutan migrasi, sisanya Minor. Siklus arc
ini habis; sisa dilaporkan ke owner.

### Status temuan siklus 2

R2 sampai R8 tertutup. R1 sebagian; sisa = S1.

### Findings siklus 3

| # | Severity | file:line | Alasan |
|---|---|---|---|
| S1 | Important (argumen) | schema-inventory.md:260-282; design.md:885-886 | Tepi manifest dalil dan module axiom tidak pernah ditulis untuk langkah 1-3, dan "content manifests stay pointing at the root throughout" mengunci keduanya ke root. Dalil butuh manifest: di langkah 1 closure dalil tanpa schema block kena "no schema block found" kecuali dalil mendeklarasi root; tapi begitu root mendeklarasi dalil di langkah 2, terbentuk siklus. Hal sama di langkah 4 untuk module axiom: tepi module axiom ke root harus dilepas ketika root menambah module axiom sebagai dependency, dan dokumen tidak menulis kapan. |
| N1 | Minor | schema-inventory.md:383-386 | Hadith axiom: 2 file, 4 baris import. Tertulis "axiom 4 files". |
| N2 | Minor | design.md:454-463 | "closures never contain two sibling modules" bertentangan dengan "siblings that share a closure already meet V2" di paragraf yang sama. |
| N3 | Minor (argumen) | design.md:77-80 | Butir "Decided inputs": "a manifest per module is the home of governance metadata", sementara decision 1 tetap proposal. Bersumber dari vault, ada sebelum amandemen. |

### Perbaikan yang disarankan Echo

1. S1: satu kalimat per langkah untuk tepi manifest dalil dan module axiom,
   termasuk kapan tepi ke root dilepas (dalil di langkah 2, module axiom di
   langkah 4), dan batasi kalimat "written once" ke empat module konten.
2. N1: "axiom 2 files (4 baris import)".
3. N2: batasi klaim ke pasangan saudara yang tak pernah satu closure.

### Yang dinilai lolos

Hitungan type per langkah benar (7, 5, 2, 1); contoh consumer entity-only;
definisi owner masuk tanpa menyatakan pemilik type; tidak ada label "decided"
untuk proposal; klaim compiler cocok kode; semua angka inventaris cocok
kecuali N1.

## Re-review 3 (2026-12-07) - Delta 5 dan 6

> Ditulis controller dari respons Echo keempat (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Satu temuan Important (argumen) di urutan migrasi langkah 1-3, sisanya Minor.

### Status temuan siklus 3

S1 tertutup untuk schema block dan siklus; sisa di langkah 1-3 = T1. N1, N2,
N3 tertutup.

### Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| T1 | Important (argumen) | schema-inventory.md:268-318; design.md:417-429, 505 | Di langkah 1, closure axiom module dan empat module konten hanya dirinya sendiri ditambah root. Padahal konten hari ini: axiom module meng-import `soul.revelation.*`; divine-alignment, human-os, universal-inversion juga; `based_on [axiom-zero]` ada di divine-alignment, riya-checker, universal-inversion. Import tanpa target error di `loader.rs:209-211`; bare ref tanpa kandidat error di `loader.rs:239`. Manifest di langkah 1 hanya membawa tepi type-level ke root; tepi entity-level tidak dideklarasikan sampai langkah 4 dan hanya lewat transitivity root. Menurut step 3 dan tabel `design.md:505`, lima module gagal di loader pada langkah 1-3. Paragraf "Checked against the written rules" tidak memeriksa resolusi nama. Bukan regresi Delta 5-6; ada sejak urutan Delta 4. |
| M1 | Minor | design.md:716 | Komentar contoh manifest menyatakan pemilik framework masih pending; sudah diputuskan. |
| M2 | Minor | design.md:871-873 | Merujuk opsi yang sudah dihapus. |
| M3 | Minor | design.md:461-463 | "what the closures never see: A.3, ..." hanya benar untuk V2 antar saudara. |
| M4 | Minor | design.md:893-894; 29-32 | "three or four schema blocks" harusnya empat; Summary menyebut dua keputusan, Status tiga. |

### Tidak bisa diverifikasi Echo

Klaim hijau tiap langkah tetap penalaran. Pertanyaan terbuka: apakah module
root boleh membungkus direktori module lain, karena module = direktori
top-level dan discovery rekursif.

### Perbaikan yang disarankan

1. T1: di langkah 1 tulis juga tepi entity-level: axiom module ke dalil;
   empat module konten ke dalil dan axiom module (riya-checker cukup axiom
   module). Tidak ada siklus karena keduanya hanya menunjuk ke root. Tambah
   resolusi nama ke paragraf "Checked against".
2. M1, M2: komentar jadi "decided ownership; name pending"; ganti rujukan
   ke opsi yang dihapus.
3. M3, M4: batasi klaim ke V2 antar saudara; "four schema blocks";
   selaraskan Summary dengan Status.

## Re-review 4 (2026-12-07) - Delta 7

> Ditulis controller dari respons Echo kelima (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** PASS.
Tidak ada temuan Critical atau Important. Empat Minor, dua di antaranya
argumen.

### Status temuan Re-review 3

T1, M1, M2, M3, M4: semua tertutup.

### Findings (Minor)

| # | Severity | file:line | Alasan |
|---|---|---|---|
| U1 | Minor | schema-inventory.md:331-333 | "eight modules, one of them types-only". Module tengah juga types-only: `artifact`, `synthesis`, `analogy` tidak punya instance di direktori sendiri. Hasil akhir ada dua module types-only, bukan satu. |
| U2 | Minor (argumen) | schema-inventory.md:321-326 vs design.md:414-415 | "discovery tidak menelusuri direktori module lain" dan "workspace root bukan module" hanya ada di inventaris. Step 3 desain menulis discovery rekursif tanpa henti di batas module. Ini aturan compiler yang belum ada di seksi 4 atau 1. |
| U3 | Minor | schema-inventory.md:298-302 | Lokasi module tengah di disk tidak ditulis; langkah 1-3 menambah satu direktori top-level baru yang tidak dihitung klaim cakupan direktori. |
| U4 | Minor | schema-inventory.md:338-339; design.md:429, 506, 795 | Error "imported target was not found" ada di `loader.rs:213-216`, bukan :209-212. |

### Yang dinilai lolos

- Urutan migrasi langkah 1-5 diperiksa terhadap keempat hal di tiap
  langkah: kepemilikan type dan schema block, siklus manifest, resolusi nama
  terhadap konten nyata, dan cakupan direktori. Tidak ada siklus di langkah
  mana pun; setiap closure memuat semua yang dipakai anggotanya.
- Tepi entity-level langkah 1 cocok dengan konten, termasuk human-os tanpa
  tepi axiom module (nol kemunculan `axiom-zero` di `human-os/`).
- Semua angka inventaris yang diulang cocok.
- Hanya A-D, lapisan type, definisi `framework`, dan opsi (ii) yang berlabel
  diputuskan; bentuk manifest tetap proposal; nama module tetap "name pending".

### Tidak bisa diverifikasi

Klaim hijau tiap langkah tetap penalaran; compiler era module belum ada.
Delta 7 saja tidak bisa dipisah dari Delta 1-6 karena tidak ada commit antar.

## Re-review 5 (2026-12-07) - Delta 8

> Ditulis controller dari respons Echo keenam (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** PASS.
Tidak ada temuan Critical atau Important. Tiga Minor.

### Verifikasi acceptance

| Target | Hasil |
|---|---|
| U1, U3 | Tertutup. Langkah 3 membuat `vocabulary/` lengkap dengan schema dan manifest; klaim cakupan menghitung direktori baru itu. Hasil akhir: delapan module, dua types-only (`vocabulary`, `framework-contract`). |
| U2 | Aturan discovery ada di seksi 1 dan seksi 4 step 3. Loader hari ini memindai seluruh direktori secara rekursif tanpa mengenali batas module; yang bisa dipakai ulang adalah scan rekursif dari direktori yang benar. |
| U4 | Tertutup. `if !found` dan diagnostik "imported target ... was not found" ada di `loader.rs:213-216`. Baris 239 tetap benar untuk bare ref tanpa kandidat. |
| Keputusan nama | `vocabulary` dan `framework-contract` konsisten di Status, Summary, Decided inputs, contoh manifest, graf, langkah 3 dan 5, daftar keputusan owner. Tidak ada nama pengganti atau pertanyaan nama yang masih terbuka. |
| Batas delta | Diff terhadap `cecf9ce` hanya menyentuh dokumen; tidak ada perubahan kode atau dependency. `git diff --check cecf9ce` bersih. Satu edit metadata di luar daftar koreksi: V3. |

### Findings (Minor)

| # | Severity | file:line | Alasan |
|---|---|---|---|
| V1 | Minor | design.md:159-168 | Catatan struktur di seksi 1 memakai present tense untuk batas module dan status workspace root, setelah klaim tentang loader hari ini. Bisa terbaca seolah loader sekarang sudah mengenali batas module. |
| V2 | Minor | report-cadence-amend1.md:550, 565-569 | Klaim grep nol "di ketiga file" tidak cocok dengan report sendiri, yang mengutip istilahnya (4 kemunculan masing-masing). Hitungan nama di desain final 21 dan 16, bukan 16 dan 12, karena koreksi controller. |
| V3 | Minor | design.md:12 | `revised 2026-12-07` pada field Date tidak tercantum di daftar koreksi controller. |

Klaim migrasi hijau tetap penalaran dari aturan tertulis, bukan hasil eksekusi.
