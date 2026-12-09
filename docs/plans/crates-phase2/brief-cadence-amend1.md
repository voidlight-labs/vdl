Konteks: arc 2 amandemen (crates fase 2 design, arah baru disetujui owner),
repo C:\Users\khayren\voidlight\vld-compiler, plan
C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\plan.md.
Brief ini dikirim ke Cadence (instans fresh); path file:
C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\brief-cadence-amend1.md.
Siklus awal: 1/3. Brief ini mengganti brief-cadence-crates-phase2.md untuk
pekerjaan berikutnya; isi brief laman tetap jadi riwayat, bukan kontrak aktif.

## Amandemen arah (disetujui owner 2026-12-06)

Pendekatan lama (validasi tiap module sendiri dengan daftar penangguhan
aturan validator) DIBATALKAN. Alasan: empat siklus review, tiap siklus
menemukan satu lengan validator yang lupa masuk daftar (V8/V9, lalu V13,
lalu body include di check_body_includes). Arah baru:

A. Aturan compiler domain-agnostic. Compiler tidak mengetahui adanya module
   atau type wajib:
   1. Type dimiliki module yang mendeklarasikannya di schema block-nya.
      Schema block boleh berisi types saja tanpa entity.
   2. Schema block opsional per module. Module yang isinya hanya entity boleh
      tidak punya schema; types datang dari dependency. Runtutan parser
      sudah ada: parse_schema_fragment.
   3. Saat assembly, union dengan satu pemilik per type. Deklarasi ganda
      type = error yang menyebut kedua module.
   4. Definisi portabilitas: satu module plus dependency yang dideklarasikan
      harus bisa dimuat di repo lain tanpa file di luar itu.
   5. Machinery module wajib lolos guard
      tests/schema_test.rs::renaming_types_needs_no_rust_change.
   Aturan lama "tepat satu schema block per project" berubah menjadi
   "opsional per module, minimal satu di seluruh rantai dependency".
B. Phase 1 = validasi urut dependency. Module divalidasi dalam urutan
   topologis; module yang sudah divalidai ikut dimuat, sehingga validator
   jalan utuh di atas gabungan module dan dependency-nya, seperti hari ini.
   Tidak ada deferral. Tidak ada daftar aturan yang ditangguhkan.
C. Tanpa resolver versi dan tanpa grammar requirement di v1. Requirement di
   manifest dicocokkan sama dengan versi module yang ada di workspace.
   Caret sebagai default requirement tetap tercatat sebagai desain masa depan
   (karena input yang sudah diputuskan: rename = major), bukan perilaku v1.
D. Konvensi konten Voidlight: kosakata bersama hidup di sebuah module
   (namanya hasil inventaris), dan keputusan itu dicatat di standar konten
   master-codex, bukan di aturan compiler.

Keputusan yang masih berstatus proposal di dokumen (belum disetujui owner,
jangan tulis sebagai diputuskan): manifest per module, mapping namespace,
tabel bump semver, split build target, consumer dalam workspace untuk v1,
warning dependency tidak dipakai, lockfile, definisi canonical.

Forbidden actions: mengubah kode, test, config, atau dokumen lain di repo
compiler; commit, push, atau operasi git yang mengubah state; menulis apa pun
di repo lain; membaca .env; spawn agent; menyatakan keputusan proposal sebagai
final.

Baca dulu:
1. C:\Users\khayren\voidlight\vld-compiler\AGENTS.md
2. C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\plan.md
3. C:\Users\khayren\voidlight\vld-compiler\docs\crates-phase2-design.md
   (keadaan saat ini, 815 baris, hasil empat siklus sebelumnya)
4. C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\echo-review-1.md
   (empat seksi review; lihat terutama Re-review 3 soal check_body_includes)
5. C:\Users\khayren\voidlight\vld-compiler\src\validator\schema.rs
   (collect_schema_errors dan semua yang dipanggilnya)
6. C:\Users\khayren\voidlight\vld-compiler\src\project\loader.rs
7. C:\Users\khayren\voidlight\vld-compiler\src\parser\schema.rs
   (parse_schema_document vs parse_schema_fragment)
8. C:\Users\khayren\voidlight\vld-compiler\tests\schema_test.rs

Izin akses baca (baca saja):
- Seluruh file .vdl dan vdl.toml di F:\voidlight-master-codex, untuk inventaris.
  Sesi lain mungkin sedang menyunting konten di repo itu; pakai isi saat
  dibaca, jangan menulis apa pun. abaikan vdl/dist.
- F:\voidlight-master-codex\.agents\skills\voidlight-vdl\SKILL.md
- Dua file vault yang sama seperti sebelumnya:
  F:\voidlight-codex\labs\projects\vdl\memory\crates-modules-phase2.md dan
  module-standard.md. Domain lain tidak diizinkan.

Koordinasi: branch feature/rename-v3 di atas commit 726a87b. Working tree
hanya berisi dua artefak arc ini yang belum ter-commit. Tidak ada writer lain.
Worktree: C:\Users\khayren\voidlight\vld-compiler, kerja serial.

Reuse targets: tidak ada kode. Fakta compiler hanya dari file yang lo buka.

Deliverables dan acceptance:
1. Inventaris schema: file baru
   C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\schema-inventory.md.
   Isi wajib: daftar semua type di schema.vdl root; untuk tiap type, module
   mana yang memakainya (lewat instance type dan lewat ref target), dengan
   angka file dan contoh path; mana yang dipakai lintas module, mana yang
   hanya satu module, mana yang tidak dipakai sama sekali; usulan split
   (type ke module pemilik mana) beserta kasus sulit, misalnya type yang
   dipakai di mana-mana atau type yang memuat ref ke type lain.
   Acceptance: setiap angka bisa ditelusuri ke perintah grep atau file.
2. docs/crates-phase2-design.md diperbarui: seksi "Decided inputs" memuat
   amandemen A sampai D; seksi 4 ditulis ulang menurut B dan C (daftar
   deferral dan sub-seksi grammar versi dihapus atau dipindah ke catatan
   masa depan); bagian yang bergantung padanya konsisten (seksi 3 soal versi,
   seksi 5, seksi 6, daftar keputusan owner). Definisi portabilitas (A.4)
   ditulis sebagai uji desain. Konvensi module kosakata bersama ditulis di
   seksi terpisah berlabel konvensi konten, dengan rujukan bahwa letak
   keputusannya di standar konten, bukan di compiler. Header Basis
   diperbetul (Arc 1 ada di commit 726a87b). L1 dan M14 dari Re-review 3
   tertutup karena jalur deferral-nya hilang.
3. Report: tambah seksi amandemen di
   C:\Users\khayren\voidlight\vld-compiler\docs\plans\crates-phase2\report-cadence-amend1.md
   (file baru): hal yang tidak pasti dari inventaris dan pertanyaan owner.

Langkah kerja:
1. Baca semua file di daftar. Acceptance: daftar fungsi yang dipanggil
   collect_schema_errors lo tulis di report, lengkap, dengan path.
2. Inventaris: jalanin grep atas master-codex untuk memetakan pemakaian
   type per module. Acceptance: tabel di schema-inventory.md dengan angka
   yang bisa lo ulang.
3. Tulis schema-inventory.md termasuk usulan split dan kasus sulit.
   Acceptance: split usulan tidak menyisakan type tanpa pemilik, dan kasus
   sulit ditulis apa adanya (termasuk kalau belum ada jawaban).
4. Tulis ulang seksi 4 dan bagian bergantung di dokumen desain. Acceptance:
   tidak ada kata deferred/deferral sebagai mekanisme aktif; tidak ada
   resolver versi sebagai perilaku v1; langkah fase ditulis bernomor dan
   setiap langkah menyebut perilaku saat dependency hilang, bersiklus, atau
   versinya tidak cocok.
5. Perbarui seksi Decided inputs, seksi konvensi konten, header, dan daftar
   keputusan owner. Acceptance: hanya A sampai D yang berlabel disetujui;
   sisanya tetap pertanyaan.
6. Self-check: grep deferral, em dash, frasa "uncommitted"; pastikan
   git status tetap menunjukkan file arc ini saja yang berubah.
7. Tulis report amandemen.

Verifikasi:
- implementer: langkah 6, plus setiap klaim compiler baru dengan path yang
  lo buka sendiri.
- controller: baca inventaris dan seksi 4, ulang beberapa angka inventaris,
  lalu dispatch Echo baru.

Evidence: perintah dan hasil ringkas untuk inventaris, daftar fungsi
collect_schema_errors, hasil self-check.

Decision owner / handoff: controller memutuskan gate; owner memutuskan
nama module kosakata bersama dan keputusan proposal lainnya. Pertanyaan yang
hanya bisa owner jawab ditulis di report, jangan ditutup dengan asumsi.

Report:
Status: DONE / DONE_WITH_CONCERNS / NEEDS_CONTEXT / BLOCKED
Gate verdict: PASS / FAIL / UNVERIFIED
| SHA | perubahan | file | test/evidence |
| N/A | <ringkasan> | <absolute paths> | <evidence atau N/A> |
Branch/worktree: feature/rename-v3
Shortcut: <daftar atau `tidak ada`>
Decision owner / handoff: controller, <pertanyaan owner atau blocker>
Verdict: <satu baris; UNVERIFIED bukan PASS>

## Delta 1 (2026-12-06) - temuan gate review siklus 1
Siklus: 2/3
Pemicu: batch temuan atas snapshot hasil amandemen.
Exception 4/4: N/A.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: docs/plans/crates-phase2/echo-review-amend1.md.

Keputusan controller (di dalam arah amandemen, bukan keputusan owner):
- E2: union yang dilihat tiap module = module itu + closure dependency
  transitifnya. Module saudara tidak saling terlihat. Step 4 mendapat satu
  validasi tambahan atas union penuh untuk A.3 (type dideklarasikan dua
  module) dan V2 antar saudara. Alternatif "validasi sekali atas union
  penuh" tetap dicatat sebagai alternatif yang ditolak beserta alasannya.
- E3: resolusi bare ref hanya dijalankan untuk entity module yang sedang
  divalidasi; entity yang sudah tervalidasi tidak di-resolve ulang. Tulis
  juga konsekuensi biayanya (validasi berjalan per module) apa adanya.
- E4: manifest per module = proposal. Perbaiki semua label.

Yang berubah:
1. E1 (wajib): koreksi klaim "asiklik". Inventaris dan dokumen desain wajib
   memuat graf ref antar-type dari schema.vdl (framework ke axiom,
   revelation, artifact; axiom ke revelation, synthesis, analogy, audit_note,
   artifact; artifact ke revelation, synthesis, analogy, audit_note;
   revelation ke audit_note; synthesis dan analogy ke revelation; buka
   F:\voidlight-master-codex\schema.vdl dan verifikasi sendiri) dan menyatakan
   bahwa V13 berjalan tanpa instance, sehingga kepemilikan type menciptakan
   tepi dependency keras. Tulis dua opsi valid yang tersedia untuk owner,
   masing-masing dengan trade-off dua arah:
   (a) satu module kosakata berisi ketujuh type (schema.vdl sekarang jadi
   module types-only); tepi antar module konten hanya berasal dari referensi
   entity; "riya-checker tidak butuh dalil" tetap benar di level entity.
   (b) berlapis: dalil memilik revelation dan audit_note (basis), module
   menengah memilik artifact, synthesis, analogy, module axiom memilik axiom,
   dan type framework harus punya satu pemilik.
   Sertakan konsekuensi (b): type framework me-ref axiom, jadi semua module
   framework perlu type axiom termuat; human-os dan riya-checker menjadi
   depend ke dalil dan axiom untuk type meski tanpa satu pun referensi entity.
   Rekomendasi dokumen: (a), dengan alasan. Pertanyaan owner nomor 2 di
   inventaris ditulis ulang dengan konstrain ini.
2. E2 dan E3: tulis ulang step 3 dan step 4 sesuai keputusan controller di
   atas; perbaiki baris tabel dan definisi canonical yang bergantung urutan.
3. E4 dan M1 sampai M5: label "decided" jadi proposal; "25+ targets" jadi 45;
   narasi contoh seksi 6 jujur soal module kosakata (manifest contoh
   mendeklarasikannya); daftar tepi inventaris mencakup
   `soul.revelation.hadith.*`; hapus "one entity per file"; baris tabel soal
   bare ref menyebut `loader.rs:239`, bukan V8.
4. Perbarui report lo (seksi siklus 2) dan ulang self-check.

Verifikasi tambahan:
- implementer: self-check ulang; graf ref antar-type diverifikasi sendiri
  dari schema.vdl.
- controller: cek graf dan step 3/4, lalu Echo baru.

## Delta 2 (2026-12-06) - keputusan owner: opsi (b)
Siklus: tetap 2/3 (keputusan owner di tengah siklus, bukan batch temuan baru).
Pemicu: owner memilih opsi (b) berlapis untuk kepemilikan type, sebelum
handoff Delta 1.
Berlaku di atas Delta 1; yang tidak disebut tetap sama.

Keputusan owner (disetujui 2026-12-06): Opsi (b) berlapis.
- dalil memilik `revelation` dan `audit_note` (lapisan dasar).
- module menengah memilik `artifact`, `synthesis`, `analogy`.
- module axiom memilik type `axiom`.
- type `framework` wajib punya tepat satu pemilik (A.3). Calon yang wajar:
  module axiom (menjadi pemilik type paling atas), atau module types-only
  terpisah di atas axiom. Tulis keduanya sebagai opsi dengan trade-off dan
  satu rekomendasi; keputusannya tetap milik owner.

Yang berubah di dokumen dan inventaris (menggantikan instruksi
"rekomendasi (a)" di Delta 1):
1. Opsi (b) berlabel diputuskan owner. Opsi (a) tetap tercatat sebagai
   alternatif yang ditolak beserta alasannya.
2. Tulis konsekuensi (b) lengkap dan apa adanya:
   - Graf ref antar-type menentukan urutan validasi: dalil, module menengah,
     lalu module axiom (atau pemilik type framework).
   - Semua module framework menjadi depend ke dalil dan ke pemilik type
     `axiom` demi deklarasi type, termasuk human-os dan riya-checker yang
     tidak menyebut satu pun entity mereka. Pernyataan "riya-checker tidak
     butuh dalil" dikoreksi: benar di level entity, salah di level type.
   - Migrasi konten: schema.vdl root dipecah menjadi tiga atau empat schema
     block; tulis urutan migrasi yang menjaga validate hijau di tiap
     langkah.
   - Manifest tiap module harus mendeklarasikan dependensi type itu, dan
     uji portabilitas A.4 memakai himpunan yang sama.
3. Usulan split di inventaris diperbarui ke (b), dengan graf yang benar-benar
   asiklik setelah pemilik type `framework` dipilih; tunjukkan grafnya.
4. Pertanyaan owner nomor 2 di inventaris diganti menjadi: nama module
   menengah, dan pemilik type `framework`.
5. Bagian dokumen lain yang menyebut opsi (a) sebagai rekomendasi
   diselaraskan.

## Delta 3 (2026-12-06) - klarifikasi owner: human-os berbasis axiom
Siklus: tetap 2/3 (klarifikasi owner di tengah siklus).
Pemicu: owner menegaskan bahwa human-os memang harus berbasis axiom.
Berlaku di atas Delta 2.

Keputusan owner: dependensi human-os ke axiom adalah perilaku yang benar.
Kondisi konten sekarang (human-os adalah satu-satunya module framework
tanpa `based_on`) adalah kekurangan konten yang belum diperbaiki, bukan alasan
untuk menghindari dependensi itu.

Yang berubah:
1. Konsekuensi "human-os menjadi depend ke pemilik type axiom" ditulis
   sebagai konfirmasi desain, bukan sebagai biaya. Hapus kalimat yang
   menyebutnya sebagai konsekuensi yang perlu dihindari.
2. Tambahkan satu butir tindak lanjut konten (di luar compiler, milik
   master-codex): human-os belum menyuplai `based_on`; perbaikannya lewat
   standar konten, bukan lewat compiler. Kasus sulit nomor 6 di inventaris
   diperbarui menjadi butir ini.
3. Graf dependency yang diimplikasi opsi (b) mencantumkan tepi human-os ke
   axiom sebagai tepi yang diharapkan, ditandai "belum ada di konten
   hari ini".

## Delta 4 (2026-12-06) - temuan re-review siklus 2 + definisi owner
Siklus: 3/3, siklus terakhir arc ini.
Pemicu: batch temuan Re-review 1 atas snapshot Delta 1-3, ditambah satu
input konsep dari owner.
Exception 4/4: N/A.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 1" di docs/plans/crates-phase2/echo-review-amend1.md.

Input owner (definisi konsep, 2026-12-06, disetujui): framework adalah satu
kesatuan kajian yang membentuk sebuah gagasan utama, misalnya Divine
Alignment Framework, yang disusun dari beberapa kajian terpisah dan menyatu.
Konsekuensi yang boleh ditulis: axiom adalah kajian, framework adalah lapisan
kesatuan di atas kajian; `framework.includes` berisi artifact dan
`framework.based_on` berisi axiom sesuai definisi itu. Yang BELUM diputuskan
owner dan tetap pertanyaan terbuka: pemilik type `framework` (opsi i vs ii)
dan nama module tengah serta module atas. Tulis opsi (i) dengan catatan bahwa
definisi owner menyiratkan lapisan atas, tanpa menyatakan keputusan.

Keputusan controller untuk R1 (di dalam arah yang disetujui): tulis ulang
urutan migrasi dengan pola kupas dari root, sehingga tiap langkah
memindahkan type yang seluruh ref-nya mengarah ke lapisan yang sudah lebih
bawah:
0. compiler era module harus ada dulu (hari ini dua schema block ditolak, F1);
   urutan ini rencana setelah implementasi, bukan yang bisa dijalankan kini.
1. schema.vdl root jadi module types-only sementara yang memiliki ketujuh
   type, dengan manifest; semua module konten mendeklarasikan dependensi ke
   sana. Deklarasi tidak berubah.
2. revelation dan audit_note pindah ke module dalil; module root kini enam
   type dan mendeklarasikan dependensi ke dalil.
3. artifact, synthesis, analogy pindah ke module tengah; module root empat
   type dan dependensi ke dalil dan module tengah.
4. axiom pindah ke module axiom; module root satu type (framework) dan
   dependensi ke ketiganya.
5. module root itulah pemilik type framework: beri nama sesuai keputusan
   owner (opsi ii). Untuk opsi (i), framework dilebur ke schema block module
   axiom yang sudah ada (satu block per module) dan module root dihapus.
Tulis status klaim "hijau di tiap langkah" sebagai penalaran terhadap aturan
yang ditulis, belum teruji, karena compiler-nya belum ada.

Yang berubah:
1. R1: urutan migrasi baru di atas di inventaris dan dokumen desain, dengan
   pemilik root dan dependensi manifest yang eksplisit di tiap langkah.
2. R2: contoh consumer diperbaiki. Instansinya memakai type `framework`
   milik pemilik framework; hapus atau jelaskan "its own schema block" dan
   "its schema declares based_on".
3. R3 sampai R8: koreksi satu baris per butir. R3: 12 file, 38 baris import.
   R4: empat module konten. R5: kalimat human-os. R6: daftar dan urutan
   dependensi yang konsisten. R7: catatan peleburan schema block untuk opsi
   (i). R8: rentang 301-328.
4. Catatan tambahan dari Echo yang layak ditulis: kalau dua saudara sama-sama
   ada di closure suatu module, V2 antar mereka tertangkap di step 3 atas
   closure itu; dan V3 hari ini tidak membawa lokasi deklarasi pertama,
   sehingga "mirroring V2" adalah perubahan kode yang akan datang.
5. Masukkan definisi owner di atas ke decided inputs dan konvensi konten.
6. Perbarui report lo (seksi siklus 3) dan ulang self-check.

Verifikasi tambahan:
- implementer: self-check ulang.
- controller: cek urutan migrasi dan contoh, lalu Echo baru. Setelah verdict
  dilaporkan ke owner, apa pun hasilnya.

## Delta 5 (2026-12-07) - temuan Re-review 2 + keputusan owner
Siklus: di luar budget 3/3, atas persetujuan eksplisit owner 2026-12-07
("oke" untuk menutup S1). Satu target sempit; stop setelah handoff.
Pemicu: batch temuan Re-review 2 atas snapshot siklus 3.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 2" di docs/plans/crates-phase2/echo-review-amend1.md.

Keputusan owner (2026-12-07): pemilik type `framework` = opsi (ii), module
types-only terpisah di atas module axiom. Tulis berlabel diputuskan; opsi (i)
jadi alternatif yang ditolak. Nama module tengah dan module atas MASIH
TERBUKA; jangan mengarang nama, pakai penanda "name pending" seperti
sebelumnya.

Yang berubah:
1. S1 (wajib): tulis tepi manifest tiap langkah migrasi untuk dalil dan
   module axiom, dan kapan tepi ke root dilepas. Arah yang disetujui
   controller: manifest ditulis untuk empat module konten di langkah 1 dan
   tetap menunjuk ke root; dalil mendapat manifest di langkah 2 bersamaan
   dengan schema block-nya (tanpa dependensi, jadi tidak pernah ada tepi
   dalil ke root); module axiom mendapat manifest di langkah 1 dengan tepi
   ke root, dan di langkah 4 tepi itu dilepas ketika type `axiom` pindah ke
   dia, diganti tepi ke dalil dan module tengah, bersamaan dengan root
   menambahkannya sebagai dependency. Kalau menurut pembacaan lo atas aturan
   dokumen arah ini masih meninggalkan siklus atau schema block hilang di
   suatu langkah, tulis apa adanya sebagai temuan di report; jangan
   dipaksakan. Batasi kalimat "written once" ke empat module konten.
2. N1: hadith axiom = 2 file, 4 baris import.
3. N2: batasi klaim soal saudara di step 4 agar tidak bertentangan dengan
   kalimat di sebelahnya.
4. N3: pada butir "Decided inputs" soal manifest per module, tulis
   eksplisit bahwa itu input dari arah crate yang sudah diputuskan sebelum
   arc ini, sedangkan bentuk manifest-nya (decision 1) masih proposal.
5. Perbarui report lo (seksi Delta 5) dan ulang self-check.

Verifikasi tambahan:
- implementer: self-check ulang.
- controller: cek langkah migrasi, lalu Echo baru. Setelah verdict dilaporkan
  ke owner.

## Delta 6 (2026-12-07) - koreksi controller atas arah Delta 5
Siklus: klarifikasi dalam siklus yang sedang berjalan (bukan siklus baru).
Pemicu: jendela dalil yang lo laporkan jujur di Delta 5. Itu kekurangan arah
aku sendiri, bukan kesalahan lo.
Berlaku di atas Delta 5.

Yang berubah (satu butir, teks saja):
1. Hapus jendela "dalil belum tercakup module mana pun" dengan pola yang sama
   seperti langkah 4: manifest dalil ditulis di langkah 1 dengan tepi ke root
   (karena dalil belum punya schema block di titik itu). Di langkah 2,
   ketika `revelation` + `audit_note` pindah ke dalil, dua manifest diedit
   atomik: dalil melepas tepi ke root, dan root menambah dalil. Tulis
   kenapa atomik: menahan tepi lama membentuk siklus, melepasnya lebih dulu
   membuat deklarasi lima type root gagal V13 karena `revelation` sudah
   pindah.
2. Perbarui paragraf "Manifest edges follow the controller's direction",
   langkah 1 dan 2, dan paragraf "Checked against the written rules" di
   inventaris, serta bagian dokumen desain yang menyebut jendela itu.
3. Perbarui report lo (seksi Delta 6) dan ulang self-check.

Verifikasi tambahan: implementer self-check; controller cek langkah 1-2 lalu
Echo baru.

## Delta 7 (2026-12-07) - temuan Re-review 3
Siklus: klarifikasi dalam siklus berjalan (target sama: urutan migrasi yang
konsisten dengan aturan dokumen sendiri di tiap langkah).
Pemicu: batch temuan Re-review 3.
Berlaku di atas Delta 6.
Temuan: seksi "Re-review 3" di docs/plans/crates-phase2/echo-review-amend1.md.

Yang berubah:
1. T1 (wajib): di langkah 1, manifest membawa tepi entity-level yang memang
   ada di konten hari ini, selain tepi ke root: axiom module ke dalil;
   divine-alignment, human-os, universal-inversion ke dalil dan axiom module;
   riya-checker ke axiom module saja. Verifikasi sendiri tepi itu dari
   import dan bare ref di master-codex sebelum menulis. Tulis untuk langkah
   2-4 tepi mana yang bertahan dan mana yang dilepas, dan cek tidak ada
   siklus di tiap langkah. Paragraf "Checked against the written rules"
   wajib mencakup resolusi nama (import target dan bare ref) di tiap
   langkah, bukan hanya type, schema block, dan siklus.
2. Pertanyaan yang dicatat Echo: tulis di inventaris di mana module root
   sementara itu hidup di disk. Arah controller: module = direktori
   top-level, jadi module root tinggal di direktori top-level sendiri
   (nama menunggu keputusan owner, tulis `<top-module>/`), dengan
   `schema.vdl` di dalamnya. Workspace root sendiri bukan module. Discovery
   module tidak menelusuri direktori module lain.
3. M1 sampai M4: koreksi satu baris per butir.
4. Perbarui report lo (seksi Delta 7) dan ulang self-check.

Verifikasi tambahan: implementer self-check; controller cek langkah 1-4 dan
tepi entity, lalu Echo baru.

## Delta 8 (2026-12-07) - keputusan owner: nama module + sisa Minor
Siklus: 1/3 (dispatch atas keputusan nama dari owner).
Pemicu: owner memutuskan nama kedua module types-only, 2026-12-07.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 4" di docs/plans/crates-phase2/echo-review-amend1.md.

Keputusan owner (2026-12-07):
- Module tengah (pemilik `artifact`, `synthesis`, `analogy`) bernama
  `vocabulary`.
- Module atas (pemilik `framework`) bernama `framework-contract`.
Keduanya berlabel diputuskan, bukan pending.

Yang berubah:
1. Ganti semua penanda "name pending" untuk kedua module di dokumen desain,
   inventaris, dan report lo: `vocabulary` dan `<top-module>` menjadi
   `framework-contract`. Nama pemilik framework di contoh manifest, graf
   dependency, urutan migrasi (langkah 3 dan 5), dan daftar keputusan owner
   ikut diperbarui. Pertanyaan owner soal nama dihapus dari daftar pertanyaan
   terbuka; daftar keputusan yang diminta dari owner disesuaikan.
2. U1: hasil akhir migrasi punya dua module types-only (`vocabulary` dan
   `framework-contract`), bukan satu.
3. U2: pindahkan aturan compiler "module discovery berhenti di batas module
   dan workspace root bukan module" ke seksi 4 dokumen desain (dan seksi 1
   kalau relevan), dengan konsekuensinya untuk step 3. Inventaris cukup
   merujuk ke sana.
4. U3: tulis lokasi `vocabulary/` di disk di langkah migrasi 3, dan hitung
   direktori top-level baru itu di klaim cakupan direktori.
5. U4: rentang error import jadi `loader.rs:213-216` di semua tempat
   (periksa sendiri barisnya).
6. Perbarui report lo (seksi Delta 8) dan ulang self-check: tidak ada sisa
   "name pending" untuk kedua module, em dash 0.

Verifikasi tambahan:
- implementer: self-check ulang.
- controller: grep sisa "name pending" dan "<top-module>", cek seksi 4, lalu
  Echo baru.

## Delta 9 (2026-12-07) - keputusan owner: enam decision point
Siklus: 1/3 (dispatch atas keputusan owner).
Pemicu: owner menyetujui enam rekomendasi controller pada 2026-12-07, dengan
dua perubahan controller yang ikut disetujui ("oke semuanya").
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.

Keputusan owner (2026-12-07), tulis berlabel diputuskan:
1. Manifest: `module.toml` per module; `vdl.toml` root menjadi workspace
   manifest.
2. Namespace: mapping dideklarasikan di module manifest, bukan prefix paksa
   dari nama module.
3. Semver: tabel bump diadopsi (rename, hapus, ubah package, penyempitan
   schema = major; additive = minor; edit konten = patch). Surface diff
   otomatis DITUNDA: bump ditulis author di v1; `vdl module diff` dicatat
   sebagai alat bantu masa depan, bukan mekanisme v1.
4. Resolusi: (a) referensi transitif diizinkan, aturan deklarasi langsung
   ditolak; (b) dependency dideklarasikan tapi tidak dipakai = warning;
   (c) definisi canonical diadopsi: module yang lolos validasi dengan
   manifest berisi name dan version; (d) lockfile di luar v1.
5. Build target: split ownership. Markdown dan TOC milik module; graph,
   search index, dan cite links lintas module milik workspace.
6. Consumer: dalam workspace untuk v1; lintas repo setelah sumber versi
   diputuskan.

Perubahan controller yang ikut disetujui:
A. Flag `library` dihapus dari desain. Build target opsional untuk semua
   module; module tanpa target mendapat warning, bukan error. Ini
   menggantikan sub-seksi "dependency-only modules" dan amandemen atas
   "minimal satu build target per module".
B. Dua baris tabel bump ("add a build target = minor", "move files = patch")
   ditandai sebagai keputusan author yang tidak dicek surface, karena bukan
   bagian dari surface (ID entity, deklarasi type, package).

Yang berubah:
1. Dokumen desain: keenam seksi menampilkan keputusan yang diputuskan;
   opsi yang ditolak tetap tercatat sebagai alternatif dengan alasannya,
   bukan dihapus. Header Status dan Summary diperbarui: semua decision point
   kini diputuskan; dokumen berstatus design decision record, bukan
   proposal. Daftar "Decisions requested from the owner" menjadi daftar
   keputusan yang sudah diambil, plus sisa yang memang masih terbuka
   (keputusan standar konten: surface mati, duplikasi passage revelation).
2. Seksi 3: surface diff otomatis keluar dari v1; tulis konsekuensinya
   (tabel bump dijalankan lewat disiplin author + review, belum ada cek
   mesin). Baris yang dicek surface dan yang tidak dipisahkan di tabel.
3. Seksi 4: hapus pertanyaan terbuka soal deklarasi langsung, warning,
   canonical, lockfile; tulis jawabannya sebagai aturan. Sub-seksi
   "Version requirements in v1" tetap.
4. Seksi 5: sub-seksi dependency-only modules ditulis ulang menurut
   perubahan A.
5. Seksi 6: consumer dalam workspace berlabel diputuskan; opsi lintas repo
   tetap sebagai catatan masa depan.
6. Inventaris: bagian yang menyebut salah satu dari keenam keputusan sebagai
   terbuka diperbarui. Bagian keputusan standar konten tetap terbuka.
7. Perbarui report lo (seksi Delta 9) dan ulang self-check: tidak ada lagi
   frasa "proposal, not decided" untuk keenam decision point; em dash 0.

Verifikasi tambahan:
- implementer: self-check ulang.
- controller: grep sisa "proposal" untuk keenam decision point, cek header
  dan seksi 3-5, lalu Echo baru.

## Delta 10 (2026-12-07) - temuan Re-review 6
Siklus: 2/3
Pemicu: batch temuan Re-review 6 atas snapshot Delta 9.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 6" di docs/plans/crates-phase2/echo-review-amend1.md.
Ratifikasi controller: koreksi di luar daftar eksplisit Delta 9 (V1-V3 dari
Re-review 5) diterima.

Keputusan controller atas W5: pertanyaan "letak schema block" dijawab oleh
aturan yang sudah ada, dan jawabannya ditulis ke seksi 1: schema block hidup
di dalam module (direktori top-level pemiliknya), boleh di file mana pun di
dalamnya karena discovery name-blind, `schema.vdl` hanya konvensi nama, dan
aturan "maksimal satu schema block per module" tetap. Root workspace tidak
memegang schema block lagi setelah migrasi. Tulis itu sebagai konsekuensi
dari A.1 dan A.2, bukan keputusan baru.

Yang berubah:
1. W1: hapus kalimat "aturan library diusulkan dan menunggu owner" di opsi C
   seksi 1; tandai aturan "minimal satu build target per module" sebagai
   standar lama yang diganti; perbaiki opsi split di seksi 5 agar tidak
   mengutip aturan lama sebagai keunggulan. Inventaris: rujukan
   "library-module discussion" menyebut aturan target opsional.
2. W2: di contoh consumer, status canonical diberikan setelah module lolos
   validasi atas closure-nya, bukan saat baca manifest; hapus "proposed
   definition".
3. W3: di contoh build v1, target Markdown axiom sudah bermigrasi ke manifest
   module axiom; root `vdl.toml` hanya konteks lama; hapus rujukan ke opsi
   library lama.
4. W4: pisahkan tabel bump jadi tiga kelompok: perubahan yang terbaca dari
   surface, edit nilai tanpa perubahan surface, dan dua baris author-only.
   Tegaskan tidak ada cek bump mesin di v1.
5. W5: tulis jawaban controller di atas di seksi 1 dan di daftar penutup.
6. W6: luruskan kalimat enforcement namespace dengan v1 (batas closure, tanpa
   cek provenance); samakan "promotes" vs "may promote" menjadi warning saja
   di v1; sempitkan label penutup: sisa yang memang keputusan compiler
   disebut terpisah dari keputusan standar konten.
7. W7: perbaiki cakupan klaim self-check di report.
8. Perbarui report (seksi Delta 10) dan ulang self-check: grep juga
   "proposed", "waits for the owner", "library".

Verifikasi tambahan: implementer self-check; controller cek W1-W5, lalu Echo
baru.

## Delta 11 (2026-12-07) - temuan Re-review 7
Siklus: 3/3, siklus terakhir.
Pemicu: batch temuan Re-review 7 atas snapshot Delta 10.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 7" di docs/plans/crates-phase2/echo-review-amend1.md.

Keputusan controller untuk X2: type `framework` tidak punya satu pun field
berflag `cite` (hanya `cites` pada type axiom, artifact, revelation,
synthesis, analogy). Jadi contoh `tazkiyah-cycle` tidak menghasilkan cite
link, dan dokumen tidak boleh menggambarkannya menghasilkan link. Perbaikan:
(a) contoh `tazkiyah-cycle` ditulis jujur: `based_on` dan `grounded_in`
hanya merender ID di frontmatter, tanpa link; (b) ilustrasi cite link
dipisah jadi skenario kedua yang singkat dan valid terhadap schema nyata:
satu entity bertipe `artifact` di module consumer (menambah deklarasi type
tersebut tidak perlu; pakai type milik `vocabulary`), dengan field `cites`
menunjuk koordinat dalil yang juga merupakan target Markdown terdaftar,
dan satu lagi yang tidak. Buka `F:\voidlight-master-codex\schema.vdl` dan
verifikasi sendiri field wajib type `artifact` sebelum menulis entity itu.

Yang berubah:
1. X1 (wajib): isi `version` pada entity contoh `tazkiyah-cycle`.
2. X2 (wajib): tulis ulang sisi output seksi 6 sesuai keputusan controller.
   Setiap klaim tentang apa yang dirender harus menyebut field dan flag yang
   menghasilkannya.
3. X3: bullet Maintainability seksi 3 diberi penanda waktu (manfaat alat
   masa depan, bukan v1).
4. X4: pisahkan tiga fungsi di alasan namespace: batas closure (visibilitas),
   mapping (diagnostik dan kebijakan semver), dan enforcement bump (belum
   ada di v1).
5. X5: inventaris memisahkan follow-up konten dari pertanyaan owner.
   Report: self-check dihitung ulang pada snapshot final dan hasil aktualnya
   dicatat, bukan hit dari snapshot sebelumnya.
6. X6: bedakan "kebutuhan type dalam closure" dari "edge minimum di
   manifest"; luruskan label graf di inventaris; pastikan tidak ada kalimat
   yang mewajibkan deklarasi langsung.
7. Perbarui report (seksi Delta 11) dan ulang self-check.

Verifikasi tambahan:
- implementer: self-check ulang pada snapshot final; entity contoh
  diperiksa field wajibnya terhadap schema nyata.
- controller: cek entity contoh terhadap schema.vdl dan klaim render, lalu
  Echo baru. Setelah verdict dilaporkan ke owner, apa pun hasilnya.

## Delta 12 (2026-12-09) - exception owner: contoh consumer dengan render nyata
Siklus: 4/4 (exception disetujui owner 2026-12-09, "oke pilihan 1").
Pemicu: batch temuan Re-review 8. Satu target: contoh consumer seksi 6
valid dan klaim render-nya sama dengan output compiler sungguhan.
Stop setelah handoff; tidak ada siklus kelima.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 8" di docs/plans/crates-phase2/echo-review-amend1.md.

Akar masalah (diakui controller): tiga siklus sebelumnya menilai contoh dari
pembacaan kode saja dan self-check grep dokumen. Mulai siklus ini, bukti
wajib berupa output render nyata.

Syarat bukti (wajib, bukan opsional):
1. Bangun satu project VDL sementara DI LUAR repo compiler dan DI LUAR
   master-codex, di direktori temp OS (mis. `$TEMP/vdl-consumer-example`).
   Isi: `schema.vdl` salinan persis dari
   `F:\voidlight-master-codex\schema.vdl`; sumber minimum yang dibutuhkan
   contoh (entity axiom `axiom-zero`, dua koordinat dalil yang dipakai);
   file contoh consumer; `vdl.toml` dengan target Markdown. Sumber boleh
   dipangkas (body boleh pendek) selama `vdl validate` hijau. Jangan
   menulis apa pun di repo compiler atau di master-codex.
2. Compiler = build dari repo ini (`cargo build --quiet`, tulis hanya ke
   `target/`). Jalankan `vdl validate` lalu `vdl compile` pada project
   sementara itu.
3. Rekam di report: perintah persis, isi file sumber contoh, isi
   `vdl.toml`, `vdl validate` output, dan potongan output Markdown yang
   relevan (baris yang memuat cite, link, dan daftar referensi
   frontmatter) apa adanya. Output yang gak sesuai harapan dilaporkan
   sebagai temuan, bukan dirapikan.
4. Setiap klaim render di dokumen desain harus bisa ditunjukkan pada output
   itu: sebut file output dan barisnya. Klaim yang tidak bisa ditunjukkan
   dihapus atau ditandai "belum diverifikasi".

Aturan desain yang sudah ketahui dan harus diikuti:
- Entity root dokumen tidak melewati `entity_preamble`
  (`src/codegen/compose.rs:221-224`), dan pengecekan `field.cite` ada di
  preamble (`:573`). Jadi cite line dan link hanya muncul pada entity yang
  dikomposisi sebagai child, bukan pada root.
- Flag `cite` hanya ada pada field `cites` (type axiom, artifact,
  revelation, synthesis, analogy). `based_on` dan `grounded_in` pada
  `framework` tidak berflag cite.
- Import dan package bersifat per file. Type `framework` mewajibkan `title`
  dan `version`; type `artifact` mewajibkan `title`.

Yang berubah:
1. Y1: skenario cite link memakai entity `artifact` yang dikomposisi
   sebagai child lewat ref `includes` berflag compose pada `framework`
   (sumber: `schema.vdl`), bukan sebagai root target Markdown. Uraian
   output diselaraskan dengan render nyata.
2. Y2: konsistensi file. Kalau prosa menyebut dua file, tiap file membawa
   `package` dan `import`-nya sendiri dan ID-nya sesuai; kalau satu file,
   prosa bilang satu file. Ikuti hasil render.
3. Asumsi target dalil terdaftar: jadikan nyata di project sementara
   (daftarkan satu koordinat sebagai target, biarkan satu tidak) dan
   tunjukkan perbedaan outputnya. Di dokumen, tandai bahwa hari ini
   `vdl.toml` master-codex belum punya target dalil.
4. Y4: label graf di inventaris menyatakan tepi = edge manifest yang
   benar-benar ditulis selama migrasi (root plus tepi entity-level di
   langkah 1), dan bedakan dari kebutuhan type dalam closure. Prosedur
   salin A.4 di dokumen desain menyebut closure transitif secara eksplisit.
5. Y3: self-check di report memakai satuan hit yang jelas (baris vs
   kemunculan) dan dihitung pada snapshot final.
6. Perbarui report (seksi Delta 12) dengan seluruh bukti render.

Larangan: mengubah kode compiler, test, atau config; menulis di repo lain;
operasi git; mengubah keputusan owner. Kalau render nyata menunjukkan
perilaku compiler yang bertentangan dengan keputusan 5 (cite links lintas
module), laporkan sebagai temuan untuk owner, jangan disesuaikan
dokumennya dengan diam-diam.

Verifikasi tambahan:
- implementer: langkah 1-3 di atas.
- controller: membaca bukti render, lalu Echo baru yang wajib mengulang
  render sendiri di direktori temp miliknya.

## Delta 13 (2026-12-09) - exception tambahan owner: sisa D12-1 sampai D12-5
Siklus: exception tambahan, disetujui owner 2026-12-09 ("gue pilih opsi 1").
Satu target sempit: cuplikan manifest contoh tidak lagi bertentangan dengan
keputusan 5, dan empat sisa Minor ditutup. Stop setelah handoff.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 9" di docs/plans/crates-phase2/echo-review-amend1.md.

Yang berubah (dokumen saja, tanpa render baru):
1. D12-1 (wajib): target dengan root `soul.revelation.quran.13.28` tidak
   lagi berada di `tazkiyah-journal/module.toml`. Pindahkan ke cuplikan
   `dalil/module.toml` (module memiliki dokumen untuk entity-nya sendiri,
   keputusan 5). Manifest consumer hanya menyimpan target miliknya. Tulis
   eksplisit di dekat bukti render: `vdl.toml` datar di project temp hanya
   alat renderer, bukan uji agregasi lintas manifest; compiler hari ini
   membangun link map dari satu manifest
   (`src/project/build.rs`, sekitar 521-547; buka dan verifikasi barisnya),
   sedangkan link map lintas module dari banyak manifest adalah perilaku
   era module yang belum teruji. Luruskan semua kalimat lain yang
   menyatakan atau menyiratkan target itu milik manifest consumer (Echo
   menunjuk sekitar :834-839, :874-880, :1027-1031). Jangan mengubah
   cuplikan sumber entity atau output render yang sudah terverifikasi.
2. D12-2: baris graf inventaris hanya memuat tepi langsung yang memang
   ditulis migrasi (divine-alignment dan universal-inversion ke
   framework-contract, axiom, dalil; human-os ke framework-contract,
   dalil; riya-checker ke framework-contract, axiom). Kebutuhan transitif
   lewat `framework-contract` ke `vocabulary` dan tepi human-os ke axiom
   yang baru diharapkan ditulis di luar graf langsung, berlabel.
3. D12-3: tandai `cites = "short"`, `cites = "none"`, dan
   `export --root` sebagai diverifikasi terhadap kode, bukan render;
   tulis fallback `short` dengan benar (heading kalau ada, selain itu ID,
   dan entity dalil di fixture tidak punya heading); betulkan klaim
   frontmatter agar cocok dengan file dalil yang hanya berisi `id` dan
   `type`.
4. D12-4: self-check di report dinyatakan dengan satuan hit (baris atau
   kemunculan) dan dihitung pada snapshot final. Untuk file report sendiri,
   cukup tulis bahwa hitungan adalah kutipan pola pemeriksaan, tanpa angka
   (angkanya berubah setiap kali seksi baru ditulis).
5. D12-5: catat kejadian heredoc terpotong dan perbaikannya di report,
   berdasarkan yang lo ingat, dilabeli sebagai rekonstruksi.

Larangan tetap: tanpa perubahan kode, test, config; tanpa menulis di repo
lain; tanpa operasi git; tanpa mengubah keputusan owner.

Verifikasi tambahan:
- implementer: grep root `soul.revelation.quran.13.28` di cuplikan manifest
  consumer = 0; sumber entity dan klaim baris render tidak berubah.
- controller: cek cuplikan manifest dan label graf, lalu Echo baru.

## Delta 14 (2026-12-09) - dua Minor sisa, dengan snapshot pembanding
Siklus: exception kedua, disetujui owner 2026-12-09 ("2": komit, lalu satu
delta terakhir untuk dua Minor, review sekali, komit lagi).
Satu target sempit; stop setelah handoff.
Pemicu: batch temuan Re-review 10.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 10" di docs/plans/crates-phase2/echo-review-amend1.md.

Snapshot pembanding: commit `7b1a201`. Diff lo sekarang bisa diperiksa
terhadap commit itu. Ubah HANYA yang disebut di bawah.

Yang berubah:
1. M1: koreksi kalimat yang menyatakan `riya-checker` tidak mereferensikan
   entity axiom (Echo menunjuk schema-inventory.md sekitar :257-263 dan
   design.md sekitar :973-983; cari sendiri semua kemunculannya). Fakta:
   `F:\voidlight-master-codex\riya-checker\riya-checker.vdl` baris 7
   memuat `based_on [axiom-zero]`, jadi riya-checker mereferensikan entity
   axiom dan punya tepi langsung ke module axiom. Yang benar: riya-checker
   tidak memakai entity dalil (nol referensi `revelation`), tetapi tetap
   butuh type dalil di closure-nya lewat `framework-contract`. Graf sudah
   benar dan tidak diubah.
2. M2: di report, hapus angka hitungan untuk file report sendiri. Untuk
   report cukup pernyataan bahwa hit adalah kutipan pola pemeriksaan.
   Angka untuk desain dan inventaris dipertahankan dengan satuan hit, dan
   dihitung ulang pada snapshot final.
3. Perbarui report (seksi Delta 14) dan self-check.

Larangan tetap: tanpa perubahan kode, test, config; tanpa menulis di repo
lain; tanpa operasi git; tanpa mengubah keputusan owner; tanpa menyentuh
cuplikan manifest, sumber entity, atau kutipan render.

Verifikasi tambahan:
- implementer: `git diff --stat 7b1a201` menunjukkan hanya file yang
  dimaksud; sebutkan di report.
- controller: cek diff terhadap `7b1a201`, lalu Echo baru.

## Delta 15 (2026-12-09) - tiga Minor sisa, disetujui owner
Siklus: exception ketiga, disetujui owner 2026-12-09 ("sekalian tutup").
Satu target sempit; stop setelah handoff.
Pemicu: batch temuan Re-review 11.
Berlaku di atas seksi sebelumnya; yang tidak disebut tetap sama.
Temuan: seksi "Re-review 11" di docs/plans/crates-phase2/echo-review-amend1.md.
Snapshot pembanding: commit `4bb3c5a`. Ubah HANYA yang disebut di bawah.

Yang berubah:
1. Laporan: hapus setiap angka hitungan untuk file report sendiri di
   seksi self-check yang disentuh Delta 12, 13, dan 14 (termasuk "report 0
   baris" untuk U+2014). Untuk report cukup pernyataan bahwa hit adalah
   kutipan pola pemeriksaan. Angka desain dan inventaris dipertahankan
   dengan satuan hit.
2. Laporan: kutipan `git diff --stat` di seksi Delta 14 dilabeli snapshot
   antara, bukan diff final.
3. Dokumen desain dan inventaris: frasa "for type declarations alone"
   diganti kalimat yang menyatakan kebutuhan type sebagai alasan minimum
   dependensi, bukan satu-satunya alasan (riya-checker juga punya referensi
   entity ke axiom).
4. Tambah seksi Delta 15 di report; untuk dirinya sendiri tanpa angka.

Larangan tetap: tanpa perubahan kode, test, config; tanpa menulis di repo
lain; tanpa operasi git; tanpa mengubah keputusan owner; tanpa menyentuh
cuplikan manifest, sumber entity, atau kutipan render.

Verifikasi tambahan:
- implementer: sebut di report bahwa diff diukur terhadap `4bb3c5a`.
- controller: `git diff 4bb3c5a`, lalu Echo baru.
