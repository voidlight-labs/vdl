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

## Re-review 6 (2026-12-07) - Delta 9

> Ditulis controller dari respons Echo ketujuh (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Keenam keputusan sudah masuk, tapi desain belum aman dijadikan kontrak
implementasi: contoh consumer dan beberapa bagian penjelasan masih
mengarahkan implementer ke perilaku yang berbeda dari keputusan owner.

### Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| W1 | Important | design.md:90-103, 588-597, 630-646 | Baris 102 bilang aturan library masih diusulkan dan menunggu owner. Opsi split yang sudah dipilih masih mengutip "minimum satu target" sebagai keunggulan. |
| W2 | Important | design.md:460-463, 565-566, 762-769 | Contoh consumer menyebut semua module canonical di langkah baca manifest, sebelum validasi, dan masih menulis "proposed definition". Canonical baru setelah lolos validasi atas closure. |
| W3 | Important | design.md:588-591, 790-808, 946-950 | Contoh build v1 masih mendapat target Markdown axiom dari root `vdl.toml`, padahal keputusan v1 memindahkan target ke pemilik module. Rujukan ke opsi library lama di :803-804 sudah tidak berlaku. |
| W4 | Important | design.md:308-324, 347-368 | Pengantar tabel bilang baris selain dua yang ditandai "machine-checkable". Edit body, audit metadata, dan locator bisa punya surface identik sebelum dan sesudah. Jangan menyiratkan ada cek mesin v1. |
| W5 | Important | design.md:205-207, 423-431, 955-966 | Diff menghapus pertanyaan letak schema (path vs konvensi `schema.vdl`) tanpa keputusan atau penjelasan. |
| W6 | Minor | design.md:239-259, 265-268, 520-521, 558-564, 955-966 | Alasan namespace masih bilang butuh mapping untuk mendeteksi "undeclared cross-module use", padahal v1 membatasi lewat closure. Tabel bilang strict mode "promotes" jadi error, blok keputusan bilang "may promote". Label "none of them compiler decisions" terlalu luas. |
| W7 | Minor | report-cadence-amend1.md:611-621; schema-inventory.md:132-134, 354 | Self-check terlalu luas: sembilan baris "open" di desain; grep "proposal" melewatkan "proposed definition". Rujukan inventaris ke "library-module discussion" perlu menyebut aturan target opsional. |

Catatan proses: koreksi desain :10-12, 167-170 dan report Delta 8 ada di
luar daftar eksplisit Delta 9 (penutupan V1-V3 Re-review 5, dideklarasikan
implementer); controller meratifikannya.

## Re-review 7 (2026-12-07) - Delta 10

> Ditulis controller dari respons Echo (reviewer fresh, setelah dua percobaan
> mati karena gateway API mati) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Contoh consumer v1 gagal validasi karena field wajib tidak diisi. Setelah
dibetulkan pun, kedua referensinya tidak menghasilkan cite link seperti yang
digambarkan di contoh output.

### Status temuan Re-review 6

W1 tertutup. W2 tertutup untuk timing canonical (contoh tetap gagal karena
X1). W3 tertutup untuk ownership, belum untuk contoh utuh (X2). W4 tertutup
di tabel (sisa di X3). W5 tertutup. W6 sebagian (sisa X4, X6). W7 sebagian
(sisa X5).

### Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| X1 | Important | design.md:732-745, 778-794; master-codex `schema.vdl:2-9`; `src/validator/schema.rs:408-417` | `framework tazkiyah-cycle` tidak mengisi `version`. Schema mendeklarasikan `field "version" text` tanpa `optional`; V6 menolak field wajib yang kosong. Diverifikasi controller terhadap `schema.vdl`. |
| X2 | Important | design.md:737-740, 802-818; `schema.vdl:2-9`; `src/codegen/compose.rs:572-587, 657-667` | `based_on` dan `grounded_in` tidak berflag `cite`; hanya `cites` pada type non-framework yang berflag. Renderer hanya memanggil jalur cite untuk field berflag `cite`. Contoh output menggambarkan link yang tidak dihasilkan contoh source. Diverifikasi controller: `grep cite schema.vdl` hanya mengenai lima field `cites`. |
| X3 | Minor | design.md:359-376; report:698-700 | Bullet Maintainability menyatakan surface yang bisa dicek mesin sudah menggantikan pertimbangan author, tanpa penanda waktu. (Temuan controller.) |
| X4 | Minor | design.md:271-276, 359-365, 570-576 | Alasan namespace masih menyatakan closure "menegakkan" semver; closure membatasi visibilitas, tidak menegakkan bump. |
| X5 | Minor | report:689-693, 702-704; schema-inventory.md:398-408 | Self-check belum memakai snapshot final; inventaris menaruh follow-up human-os di bawah "Open questions". |
| X6 | Minor | design.md:884-896; schema-inventory.md:219-231, 332-337 | "manifest must declare the type dependencies it needs" dan graf berlabel edge deklarasasi langsung dapat dibaca mewajibkan deklarasi langsung yang sudah ditolak. |

### Perbaikan yang disarankan Echo

1. Isi field entity `version` di contoh.
2. Pisahkan ilustrasi cite dari `based_on` dan `grounded_in`, atau pakai field
   berflag `cite`.
3. Tandai otomasi semver sebagai manfaat alat masa depan; bedakan kebutuhan
   closure dari deklarasi langsung; ulang self-check pada snapshot final.

Tidak bisa diverifikasi Echo: isolasi Delta 10 baris demi baris (tidak ada
snapshot antar).

## Re-review 8 (2026-12-07) - Delta 11, siklus 3/3

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Contoh `tazkiyah-reading-list` valid terhadap schema jika kedua entity berada
dalam satu file, tapi tidak menghasilkan baris `**Cites:**` atau link yang
dijanjikan. Renderer melewati preamble untuk entity root. Siklus 3/3 selesai.

### Status temuan Re-review 7

X1 tertutup. X2 sebagian (lihat Y1). X3, X4 tertutup. X5 sebagian (Y3). X6
sebagian (Y4). Isolasi Delta 11 tidak bisa diverifikasi dari diff.

### Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| Y1 | Important | design.md:734-738, 844-858; `src/codegen/compose.rs:98-109, 218-227, 555-587` | Target Markdown menjadikan `tazkiyah-reading-list` root. `render_entity` hanya memanggil `entity_preamble` saat `!is_root` (:221-224); pengecekan `field.cite` (:573) ada di preamble. Entity root tidak mengeluarkan `**Cites:**` maupun link, dalam mode mana pun. Diverifikasi controller terhadap `compose.rs`. |
| Y2 | Important | design.md:741-763; `src/parser/schema.rs:428-450, 511-533`; `src/project/loader.rs:228-240` | Prosa bilang "Two of its files", tetapi satu blok kode berbagi satu `package` dan satu set `import`. Jika artifact ada di file kedua, ID-nya berbeda dan `ar-rahman` tidak resolve. |
| Y3 | Minor | report-cadence-amend1.md:543, 550, 568-569, 705, 708, 772-774 | Klaim self-check tidak cocok dengan file (hit dan atribusi seksi). |
| Y4 | Minor | schema-inventory.md:219-234, 276-289, 337-342; design.md:540-552, 575-579 | Label graf dan instruksi salin A.4 dapat membuat pembaca menyalin himpunan yang berbeda dari prosedur migrasi. |

### Perbaikan yang disarankan Echo

1. Ubah "Two of its files" menjadi satu file berisi dua entity.
2. Untuk skenario link, jadikan artifact yang punya `cites` child yang
   dikomposisi (ref `includes` berflag compose), bukan root Markdown.
3. Selaraskan graf dengan edge manifest migrasi, sebut closure transitif di
   A.4, betulkan self-check.

## Re-review 9 (2026-12-09) - Delta 12, siklus 4/4 (exception owner)

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya. Echo
> mengulang render sendiri di direktori temp miliknya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Render independen lulus dan cocok dengan kutipan output utama. Tapi contoh
`module.toml` masih menaruh target dalil di manifest consumer, berlawanan
dengan aturan kepemilikan target yang diputuskan. Graf inventaris juga masih
salah kalau dibaca sebagai tepi manifest langsung. Siklus 4/4 selesai.

### Bukti render independen

Salinan baru tanpa `dist`; `schema.vdl` identik dengan master-codex
(SHA-256 `49071609f17e941285115a55a166211b821f9a0f8fdc6bc728a852bd45c72080`);
build, validate, compile exit 0. Kedua output cocok byte-for-byte dengan file
implementer dan baris per baris dengan kutipan Delta 12. Direktori reviewer:
direktori temp di luar repo, `echo-consumer.DULemuoW`.

### Status temuan Re-review 8

Y1, Y2 tertutup. Y3 belum (D12-4). Y4 sebagian (D12-2).

### Findings

| # | Severity | file:line | Alasan |
|---|---|---|---|
| D12-1 | Important | design.md:605-608, 714-736, 834-839, 874-880, 1027-1031 | Target berroot `soul.revelation.quran.13.28` ada di `tazkiyah-journal/module.toml`, padahal entity-nya milik dalil. Seksi 5: module memiliki dokumen untuk entity-nya sendiri. Fixture render memakai satu `vdl.toml` datar tanpa `module.toml`. Render membuktikan link antar dua target dari satu manifest, bukan bahwa consumer boleh memiliki target dalil atau bahwa agregasi lintas manifest sudah diuji. Diverifikasi controller terhadap cuplikan manifest di dokumen. |
| D12-2 | Minor | schema-inventory.md:219-244, 278-294, 308-343 | Label graf bilang setiap panah = tepi manifest yang ditulis, tetapi empat baris modul konten masih mencantumkan `vocabulary` langsung, `riya-checker` mencantumkan `dalil` langsung, `human-os` mencantumkan tepi axiom yang baru diharapkan. Tepi langsung akhir menurut migrasi: divine-alignment, universal-inversion ke framework-contract, axiom, dalil; human-os ke framework-contract, dalil; riya-checker ke framework-contract, axiom. |
| D12-3 | Minor | design.md:834-839, 870-887 | `short`, `none`, dan `export --root` tidak dijalankan dalam render dan tidak ditandai demikian. Untuk fixture ini `short` jatuh ke ID polos (entity dalil tanpa heading). Klaim "kedua frontmatter membawa daftar ref" tidak cocok dengan file dalil. |
| D12-4 | Minor | report-cadence-amend1.md:981-991 | Hitungan self-check tidak cocok snapshot final: 7 kemunculan `name pending` (bukan 5), 3 kemunculan `209-211` (bukan 0). Semua kutipan pemeriksaan. |
| D12-5 | Minor | report-cadence-amend1.md:797-829 | Kejadian heredoc terpotong dan perbaikannya tidak tercatat di report. |

## Re-review 10 (2026-12-09) - Delta 13, exception tambahan owner

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** UNVERIFIED.
Kontradiksi kepemilikan target D12-1 tertutup. Gate belum bisa PASS karena
snapshot persis sebelum Delta 13 tidak tersedia untuk membuktikan bahwa tidak
ada edit di luar delta. Temuan isi yang tersisa Minor.

### Status temuan Re-review 9

| Butir | Status |
|---|---|
| D12-1 | Tertutup. Kedua cuplikan TOML di-parse: consumer hanya punya target `tazkiyah-cycle`; root dalil hanya di cuplikan `dalil/module.toml`. `src/project/build.rs:370-374, 521-548` memuat satu manifest dan membangun link map dari `manifest.markdown`. |
| D12-2 | Tertutup untuk graf: 8 simpul, 16 tepi langsung, asiklik. Satu kontradiksi prosa (M1). |
| D12-3 | Tertutup. `compose.rs:572-587, 595-617`: `None` melewati cite; `Short` memakai heading nonkosong atau fallback ID. |
| D12-4 | Belum tertutup (M2). |
| D12-5 | Tertutup. Dilabeli rekonstruksi dari ingatan, bukan transkrip shell. |
| Sumber dan output Re-review 9 | Terverifikasi: `diff -r` atas fixture implementer dan salinan Echo tanpa perbedaan; blok VDL di desain identik dengan `tazkiyah.vdl`. |
| Scope perubahan | Sebagian. Hanya enam dokumen arc berubah, tanpa staging atau perubahan kode. Tidak bisa diisolasi dari `400cd06` apakah ada edit lain sejak handoff Delta 12. |

### Findings (Minor)

| # | Severity | file:line | Alasan |
|---|---|---|---|
| M1 | Minor | schema-inventory.md:257-263; design.md:973-983 | Keduanya bilang `riya-checker` tidak mereferensikan entity axiom. `riya-checker.vdl:7` memuat `based_on [axiom-zero]`. Graf benar; prosa di sekitarnya salah. |
| M2 | Minor | report-cadence-amend1.md:1062-1065 | Report final: 8 hit `name pending`, 8 hit `<top-module>`, 4 hit `209-211`. Report menulis 6 dan 0. |

## Re-review 11 (2026-12-09) - Delta 14, dengan snapshot pembanding

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL (tiga Minor, tanpa
Important). Gate gagal pada acceptance M2: self-check final masih mencantumkan
angka untuk report itu sendiri. M1 tertutup. Diff pembanding membuktikan
tidak ada perubahan di kode, test, config, cuplikan manifest, sumber entity,
kutipan render, graf, atau keputusan owner.

### Verifikasi

| Butir | Hasil |
|---|---|
| Batas delta | Echo menjalankan `git diff 7b1a201` sendiri. Perubahan di desain dan inventaris terbatas pada dua paragraf riya-checker per dokumen; kedua brief hanya menambah dispatch. Tanpa staged diff, file untracked non-ignored, atau error whitespace. |
| M1 | Tertutup. `riya-checker.vdl:7` `based_on [axiom-zero]`; nol hit `revelation` di direktori riya-checker. Klaim "tidak mereferensikan axiom" yang tersisa membahas human-os. |
| M2 | Sebagian. Angka desain dan inventaris cocok dengan hitung ulang (`proposal` 1, `proposed` 2, `library` 4, `machine-checkable` 2; inventaris 0 dan 0). |
| Build, test, render | Tidak diulang; cuplikan yang dirender tidak berubah. |

### Findings (Minor)

| # | file:line | Alasan |
|---|---|---|
| 1 | report-cadence-amend1.md:983, 1048, 1123 | Self-check Delta 14 masih menulis `report 0 baris` untuk U+2014; self-check Delta 12 dan 13 juga masih menghitung report untuk pola itu. Angkanya tidak salah. |
| 2 | report-cadence-amend1.md:1145-1157 | Kutipan `git diff --stat` (4 file, 61+/18-) adalah snapshot antara, bukan diff final (5 file termasuk brief Echo, 182+/20-). |
| 3 | design.md:973-981; schema-inventory.md:259-264 | `for type declarations alone` terbaca bertentangan dengan kalimat berikutnya soal referensi entity riya-checker ke axiom. |

## Re-review 12 (2026-12-09) - Delta 15, dengan snapshot pembanding

> Ditulis controller dari respons Echo (reviewer fresh) apa adanya.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL (tiga Minor, tanpa
Critical atau Important). Tiga temuan Re-review 11 tertutup, tapi Delta 15
mengedit self-check Delta 11 di luar batas yang disetujui dan menambahkan
klaim self-check yang keliru. Gate gagal pada batas edit dan akurasi
laporan implementer, bukan pada dokumen desain.

### Verifikasi

| Butir | Hasil |
|---|---|
| Snapshot pembanding | Echo menjalankan `git diff 4bb3c5a`: lima file dokumen (termasuk brief Echo), tanpa staged diff, untracked non-ignored, atau error whitespace. |
| Batas desain dan inventaris | Masing-masing satu hunk soal alasan minimum dependensi. Cuplikan manifest, sumber entity, kutipan render, graf, keputusan owner tidak berubah. Tanpa perubahan kode, test, config. |
| Angka report sendiri | Tertutup untuk self-check Delta 12-15. Hitung ulang desain/inventaris cocok. |
| Diff-stat Delta 14 | Tertutup, dilabeli snapshot antara. |
| Alasan minimum dependensi | Tertutup. Frasa lama nol hit; redaksi baru cocok dengan `riya-checker.vdl:7`. |

### Findings (Minor, semuanya di file report implementer)

| # | file:line | Alasan |
|---|---|---|
| 1 | report-cadence-amend1.md:755-758, 1235-1236 | `report 0` untuk U+2014 ikut dihapus dari self-check Delta 11, padahal seksi baru bilang Delta 11 dibiarkan. |
| 2 | report-cadence-amend1.md:1233-1235 | Klaim "setiap hit adalah kutipan pola di Delta 8-14" keliru: frasa yang dicari muncul juga di Delta 15 sendiri. |
| 3 | report-cadence-amend1.md:773-775 (dan :705) | `report 4 hit` untuk `name pending` adalah angka historis untuk report sendiri; tidak berubah terhadap `4bb3c5a`. Sisa historis, di luar scope. |
