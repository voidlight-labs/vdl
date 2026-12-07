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
