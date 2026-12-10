# Echo review 1: rename v3

**Tanggal:** 2026-12-06
**Snapshot:** `feature/rename-v3`, working tree di atas `c186584`, belum ada commit
**Status:** DONE_WITH_CONCERNS
**Gate verdict:** FAIL

> Catatan controller: file ini ditulis controller dari respons Echo apa adanya.
> Echo tidak menulis file karena batasan perannya. Isi temuan milik Echo.

Verdict Echo: rename bisa lolos dry-run lalu meninggalkan proyek berubah saat
reload gagal. Ada juga skip senyap yang belum ditutup dan edit deklarasi yang
melanggar langkah 6.

## Findings

Lokasi relatif terhadap repo root.

| Severity | Lokasi | Evidence dan alasan |
|---|---|---|
| Important | `src/rename.rs:397-406,442-458,724-765`; `src/parser/schema.rs:192-204`; `src/cli/mod.rs:435-444` | Simulasi menerima hasil yang parser tolak setelah penulisan. Untuk ID global `old` dan `import old as target`, rename ke `text` lolos guard nama: lexer mengembalikan `Token::Text`, dan `word()` mengembalikan `"text"`. Simulasi memetakan import sebagai string. Edit menghasilkan `import text as target`, tetapi parser import hanya menerima `Token::Identifier`. Dry-run tidak menangkap ini; `--write` menulis dulu, baru loader menolak. Jejak statis, belum dijalankan. |
| Important | `src/rename.rs:1139-1146,1179-1194`; `src/lexer/mod.rs:238-250,281-298` | H3 bukan sekadar jalur defensif. Untuk pembuka body dengan byte `{` lalu CRLF, lexer menerima whitespace pembuka dan konten body dimulai pada `\n`. `raw_line_offsets` justru menghitung `\r` dan `\n` itu sebagai dua batas baris. Kalau baris body pertama adalah include yang harus dipetakan, pencari offset membaca baris kosong lalu `continue` tanpa laporan. Guard resolusi memeriksa replacement yang direncanakan, bukan memastikan edit tercatat. Pada body compose, include ke ID lama bisa baru ditolak setelah penulisan. Counterexample dari penelusuran kode, belum dijalankan. |
| Important | `src/rename.rs:461-476,724-729`; `tests/rename_test.rs:1133-1135` | Langkah 6 dilanggar dan test mengunci pelanggarannya. Semua anggota closure mendapat `Declaration`, termasuk empat descendant fixture yang nama lokalnya identik. Ini menjelab output `binding-contract -> binding-contract` dan `declaration 5`. Untuk descendant dengan ejaan dotted atau quoted, helper yang sama juga bisa mengubahnya menjadi bare. Kalau descendant memang harus mendapat edit deklarasi, kontraknya perlu diputuskan eksplisit dan ejaan aslinya dipertahankan. |
| Important | `src/rename.rs:972-989,1040-1059`; `src/cli/mod.rs:485-510`; `src/project/loader.rs:66-75` | PathMap dan audit masih bisa melewatkan folder tanpa laporan. Loader masuk ke direktori tersembunyi, tetapi planner dan audit melewatinya. Folder `.archive/old` bisa memuat source yang berhasil di-rewrite dan divalidasi tanpa pernah dipindah atau dilaporkan. Kedua walker memakai `entries.flatten()` dan `is_dir()` yang membuang error. `is_dir()` mengikuti symlink atau junction tanpa cek identitas dan containment sebelum menjadwalkan move. |
| Important | `src/rename.rs:101-125,217-285`; `src/cli/mod.rs:435-444`; `docs/ROADMAP.md:31-41` | Klaim atomik tidak sesuai perilaku saat gagal. Semua source edit ditulis dulu, folder dangkal dulu lalu file, tetapi `?` berhenti pada kegagalan pertama tanpa rollback atau daftar operasi yang sudah berhasil. Error memuat path operasi yang gagal, bukan state yang perlu dipulihkan. Test di `src/rename.rs:1304-1338` cuma menguji kegagalan pada satu move. |
| Important | `src/cli/mod.rs:436-465`; `tests/rename_test.rs:1058-1081` | Acceptance audit belum lengkap. Test re-plan untuk OLD hanya membuktikan head hilang, bukan semua descendant lama. Kode punya loop untuk semua ID lama, tetapi tidak ada test yang memicu cabang itu atau cabang tujuan hilang pasca-apply. |
| Important | `tests/rename_test.rs:102-120,813-818` | Test v3 mengulang masalah CRLF yang dibetulkan di v2. Fixture disalin byte-for-byte; assertion header head mengharuskan `\n` langsung setelah nama package. Dengan `core.autocrlf=true` dan tanpa atribut `eol`, assertion ini bisa gagal. Masalah portabilitas test, bukan klaim bahwa run implementer gagal. |
| Important | `docs/plans/rename-v3/brief-cadence-rename-v3.md:7-17`; `src/project/loader.rs:129,148,193` | Loader di luar daftar file yang disetujui di brief implementasi. Perubahannya masuk akal dan tidak terlihat mengubah semantik load, tetapi controller perlu mengesahkan perluasan scope secara eksplisit. |
| Minor | `src/parser/schema.rs:195-211`; `src/rename.rs:91-96,442-458`; `src/cli/mod.rs:371-377` | Detail import di dry-run tidak utuh. Span berakhir sebelum `*` atau `as alias`; CLI mencetak splice. Rewrite tetap mempertahankan `*` dan alias di disk. |
| Minor | `docs/cli.md:145-166`; `AGENTS.md:108-116`; `src/rename.rs:923-950` | Dokumentasi menjanjikan lebih dari yang diuji atau dilakukan. Hanya file head yang diganti nama jika basename-nya cocok. Hidden subtree dikecualikan. `AGENTS.md` menyebut audit tujuan setelah reload, padahal pengecekan dilakukan sebelumnya. |

## Acceptance langkah 1-12

| Langkah | Penilaian | Bukti |
|---|---|---|
| 1. Fixture | Sebagian | Delapan file dan semua bentuk ada. Urutan eksekusi validate sebelum perubahan tidak bisa diverifikasi dari diff. |
| 2. Closure test gagal duluan | Sebagian | `tests/rename_test.rs:807-879` menguji package, wildcard, quoted ref, move, validate. Dua assertion bare cuma mencari substring. Kronologi tidak bisa diverifikasi dari diff. |
| 3. Closure dan batas titik | Terpenuhi dari inspeksi | `src/rename.rs:289-303,1263-1272`. |
| 4. Span dan domain guard | Sebagian | Metadata baru terbawa; run guard tidak diverifikasi. Field baru pada struct publik mengubah API untuk pemakai struct literal. |
| 5. Simulasi dan guard | Sebagian | Simulasi tidak memvalidasi sintaks sumber hasil splice. |
| 6. Source edits | Sebagian | Deklarasi bukan head-only. |
| 7. Repro Gap B | Sebagian | H1 dan H2 cocok dengan `c186584:src/rename.rs:658-697`. H3 tidak terbukti mustahil. |
| 8. PathMap | Sebagian | Scan belum lengkap; kegagalan tengah tidak memberi status. |
| 9. Audit | Sebagian | Dua jalur error audit belum diuji langsung. |
| 10. Dry-run | Sebagian | Total deklarasi salah, detail import terpotong. |
| 11. Dokumentasi | Sebagian | Klaim atomik dan coverage path belum didukung. |
| 12. Handoff | Terpenuhi sebagai artefak | Report memanta laftar test dan ringkasan perintah. |

## Test honesty

Dua perubahan v2 mengikuti plan. Normalisasi CRLF v2 tidak menghapus
assertion isi, urutan, atau indentasi. Echo tidak mengulang test, clippy, fmt,
atau dry-run. `git diff HEAD --check` selesai tanpa error whitespace.

## Shortcut ledger

| File:line | Apa yang dilewati | Pemicu revisit |
|---|---|---|
| `src/rename.rs:1139-1146,1179-1194` | Re-lex gagal atau offset include tidak ketemu: edit dilewati tanpa error. | Sekarang. Shortcut menyentuh integritas rewrite. |

## Re-review 1 (2026-12-06) - siklus 2

> Ditulis controller dari respons Echo kedua (reviewer fresh) apa adanya.
> Echo tidak menjalankan test; temuan berasal dari jejak statis.

**Status:** DONE_WITH_CONCERNS. **Gate verdict:** FAIL.
Satu Important kontestabel, satu Important kejujuran laporan, sisanya Minor.

Verdict: delapan dari sembilan temuan siklus 1 tertutup dan repro dinilai jujur,
tapi Delta 1 butir 3 hanya selesai separuh (model tidak dimuat ulang dari teks
splice) dan butir 1 memilih refusal yang berbeda dari kontrak dan tidak punya test.

### Findings

| Severity | Lokasi | Evidence dan alasan |
|---|---|---|
| Important | `src/rename.rs:592-626`; `report-cadence.md:261-266`; `docs/cli.md:170-171` | Delta 1 butir 3 minta lex, parse, dan muat ulang model dari teks hasil. `verify_spliced_sources` hanya lex dan `parse_schema_fragment` per file. Pemeriksaan lintas file tetap hanya jalan di `simulate()`. Laporan implementer menyebut model dimuat ulang, tidak sesuai kode. Tidak ditemukan divergence konkret antara `simulate()` dan hasil splice. |
| Important (kontestabel) | `src/rename.rs:438-467`; `docs/cli.md:150-152`; `docs/ROADMAP.md:34-35` | Descendant yang dideklarasi dengan ejaan quoted atau dotted full-ID kini di-REFUSE. Delta 1 butir 1 menyebut ejaan dipertahankan, plan.md:95 menyebut tidak perlu refusal. Kalau ejaan dipertahankan, ID lama bertahan dan `verify_no_old_ids` baru gagal setelah tulisan. Refusal ini tidak punya test, sedangkan docs mengklaimnya. |
| Minor | `src/rename.rs:105-130` | Kegagalan parsial hanya untuk move; tulisan source edit per file berhenti lewat `?` tanpa daftar file yang sudah ditulis. |
| Minor | `src/rename.rs:1058-1068,1622-1654`; `src/cli/mod.rs:498-534` | Cek containment hanya bila `symlink_metadata().is_symlink()`; junction Windows bukan symlink menurut std. `stale_folders` mengikuti link tanpa cek containment. Walker mengikuti symlink direktori tanpa guard siklus, sama seperti loader. |
| Minor | `src/cli/mod.rs:375-386`; `tests/rename_test.rs:1140-1146` | Cabang dry-run `as alias` untuk baris Import tidak di-assert test. |
| Minor | `src/rename.rs:1318-1329` | Tiga `continue` tanpa laporan di `collect_include_edits`; ketiganya bukan skip senyap baru. |

### Penutupan temuan siklus 1

Semua tertutup kecuali sisa Minor: junction (temuan 4) dan kegagalan parsial
untuk tulisan source edit (temuan 5).

### Butir 1-9 Delta 1

Butir 1 sebagian (refusal menyimpang, tanpa test); butir 3 sebagian (parse
saja); butir 2 terpenuhi dengan sisa assertion alias; sisanya terpenuhi.
Butir 5: jalur symlink tidak terverifikasi di mesin ini.

### Rekomendasi Echo

1. Test e2e untuk refusal descendant quoted full-ID, setelah controller
   memutuskan refusal atau rewrite ke bare local.
2. Perbaiki kalimat laporan dan docs/cli.md agar hanya menyebut lex dan parse,
   atau lengkapi `verify_spliced_sources` dengan pembangunan model dari teks
   splice.
3. Assertion dry-run untuk bentuk `import ... as alias`.

## Re-review 2 (2026-12-06) - siklus 3/3

> Ditulis controller dari respons Echo ketiga (reviewer fresh) apa adanya.
> Echo tidak menjalankan test; temuan dari inspeksi statis. Delta siklus 2 ke 3
> tidak bisa diisolasi lewat diff karena belum ada commit; diidentifikasi dari
> report siklus 3 dan mtime file.

**Status:** DONE_WITH_CONCERNS. **Gate verdict siklus 3: PASS** (sisa Minor,
tidak masuk fix loop).

Verdict: kedua temuan Important tertutup sesuai adjudikasi, lima butir Delta 2
terpenuhi, tidak ditemukan regresi dari perubahan siklus 3.

### Findings (semua Minor)

| Lokasi | Temuan |
|---|---|
| `report-cadence.md:185-192` | Seksi "Shortcut" masih mendeklarasikan skip senyap yang sudah dicabut dari kode. Deklarasi basi. |
| `src/rename.rs:142-146` vs `283-294` | `not attempted:` dicetak kosong kalau tidak ada, sedangkan `PathMap::apply` mencetak `none`. |
| `src/rename.rs:1580-1591` | Unit test `apply` cuma pakai dua file; cabang "belum dicoba" untuk tulisan source edit tidak tercakup. |
| `src/rename.rs:481-484` | `unwrap_or("")` pada ejaan deklarasi: refusal dilewati tanpa laporan kalau `id_span` kosong. Saat ini tidak terjangkau karena parser selalu mengisinya. |
| `tests/rename_test.rs:1407-1412` | "Tidak ada file berubah" hanya dicek lewat substring di `head.vdl`. |
| `AGENTS.md:110-112,120-121` | Belum menyebut refusal descendant full-ID dan laporan kegagalan untuk tulisan source edit. |
| `src/rename.rs:1003-1005` | `continue` tanpa laporan saat body tidak punya owner; bukan skip senyap nyata. |

### Sisa yang diakui implementer

Junction Windows (cek containment hanya lewat `is_symlink()`), `stale_folders`
mengikuti link tanpa cek containment, walker tanpa guard siklus symlink, tiga
`continue` kondisi bisnis di `collect_include_edits`. Semua tetap Minor:
`stale_folders` hanya menghasilkan warning dan perilakunya sama dengan loader.
Junction satu-satunya yang layak di-revisit karena bisa menjadwalkan move keluar
project.

### Klaim docs

`plan.md:3` masih berstatus "draft, menunggu approval owner" padahal ROADMAP
mencatat done.

## Review CI fix 1 (2026-12-09)

Teks review di bawah ditulis controller menyalin response echo fresh
(independen, bukan instans cadence). Brief: `brief-cadence-ci-fix-1.md`.

| Severity | Lokasi | Bukti |
|---|---|---|
| Minor | `docs/plans/rename-v3/report-cadence.md:467-471` | Laporan mencatat `cargo test --lib rename`: 13 lulus, 0 gagal, dan dengan benar mengecualikan test `cfg(unix)`. Frasa "membuktikan tidak ada regresi pada modul rename" terlalu luas. Hasil yang dilaporkan cuma menunjukkan 13 test yang dijalankan di Windows tidak gagal. Echo tidak menjalankan ulang Cargo atau rustfmt. |

- **A. Diagnosis valid untuk fixture ini.** `collect_directories` masuk ke `.links` dan mengikuti symlink lewat `fs::metadata`; target `outside` kosong, jadi tidak ada descendant yang menjadi kandidat. `plan_path_map` melewati `.links` karena namanya tidak cocok dan melewati `.links/attack-vectors` karena target kanoniknya sibling di luar `root`. Tidak ada folder terjadwal. Dari dua sumber, `schema.vdl` bukan head dan tidak berada di folder yang dipindah; hanya `attack-vectors.vdl` yang memenuhi `head_file_moves`, sehingga dijadwalkan ke `vessel.vdl`. Asersi lama menolak move yang sah itu.
- **B. Ketiga butir brief tercakup.** `all` pertama menolak move folder; `all` kedua menolak setiap `from` dengan prefix komponen `root/.links`, termasuk symlink itu sendiri. Asersi terakhir mewajibkan tepat satu move dengan `from`, `to`, dan `is_folder` yang benar. Jadi dua asersi negatif tidak bisa membuat hasil kosong lolos. Fixture ini tidak menguji isi target eksternal yang tidak kosong.
- **C. Pemeriksaan manual tidak menemukan hambatan kompilasi di Linux.** `moves()` mengembalikan `&[PathMove]`; `iter().all(...)` memberi closure `&PathMove`, dan `is_folder` bertipe `bool`. `root.join(...)` menghasilkan `PathBuf`, cocok untuk field `from` dan `to` serta argumen `starts_with`, yang menerima `AsRef<Path>`. `expected` bertipe `[PathMove; 1]` dan `as_slice()` menghasilkan `&[PathMove]`. `PathMove` derive `Debug, Clone, PartialEq, Eq, PartialOrd, Ord`: `assert_eq!` perlu `PartialEq` dan `Debug`, dan format `{:?}` juga didukung. Planner memanggil `moves.sort()`; untuk satu elemen, urutan tidak berpengaruh. Di Linux, prefix dan kesetaraan path dibandingkan per komponen, bukan lewat resolusi symlink. Loader mempertahankan path dari root fixture dan planner memakai kanonikalisasi hanya untuk containment, jadi tidak ada perbedaan bentuk path yang terlihat. Test bisa gagal sebelum asersi jika operasi setup, load, atau plan mengembalikan error; asersi sendiri gagal jika jumlah move, salah satu path, atau flag berbeda dari ekspektasi.
- **D. Batas delta sesuai.** Diff terhadap `9a22a61` hanya mengubah satu test di `src/rename.rs:1731-1756` dan menambah seksi laporan di `docs/plans/rename-v3/report-cadence.md:440-488`. Brief dispatch sendiri terlihat sebagai file untracked, terpisah dari delta tracked. Selain catatan Minor di atas, laporan membedakan bukti Windows dari hasil Linux yang belum ada.
- **E. Dokumentasi masih akurat.** `AGENTS.md:199-202` tidak perlu diubah. Guard `#[cfg(unix)]` tetap ada dan kode containment tidak berubah.

Status laporan cadence: DONE untuk delta dan pelaporannya.

Gate verdict: UNVERIFIED. Lulus di Linux belum terverifikasi: test ini tidak
bisa dikompilasi atau dijalankan di mesin Windows ini tanpa lingkungan Linux,
dan tidak ada lingkungan Linux yang bisa dipakai. Bukti menunggu CI ubuntu.

Shortcut ledger: tidak ada di delta CI-1.

## Review PATH-1 (2026-12-09)

Teks review di bawah ditulis controller menyalin response echo fresh
(independen, bukan instans cadence). Delta: relatifkan path absolut mesin
owner di dokumen branch ini. Brief: `brief-cadence-path-cleanup.md`.

| Severity | Lokasi | Bukti |
|---|---|---|
| Important | `docs/plans/crates-phase2/report-cadence-amend1.md:815-820` | Blok repro mengganti perintah pindah direktori dengan `cd <repo compiler>`. `bash -n` menolaknya: `<` dan `>` dibaca sebagai operator redireksi. Blok yang diperkenalkan sebagai perintah verifikasi jadi tidak bisa disalin dan dijalankan. |
| Important | `docs/plans/crates-phase2/brief-cadence-amend1.md:60-63`, `docs/plans/crates-phase2/brief-cadence-crates-phase2.md:25-30`, `docs/plans/rename-v3/brief-cadence-rename-v3.md:28-35` | Sepuluh referensi file atau direktori masih mencampur `/` dan `\`, misalnya `src/validator\schema.rs`. Ini bukan path portabel di POSIX dan bertentangan dengan klaim laporan bahwa path relatif compiler memakai slash maju. |
| Minor | `docs/plans/rename-v3/brief-echo-rename-v3.md:1-3`, `docs/plans/rename-v3/report-cadence.md:4-5` | Frasa `repo compiler` terbelah di dua baris. Markdown biasa tetap merendernya sebagai satu frasa, tapi teks mentahnya canggung, terutama karena `compiler` berdiri sendiri tepat sebelum field `SHA`. |
| Minor | `docs/plans/rename-v3/brief-cadence-path-cleanup.md:8,21-28`, `docs/plans/rename-v3/report-cadence.md:492` | Brief yang dirujuk laporan masih untracked dan berisi contoh path mesin asli. Brief ini bukan bagian dari delta tracked, jadi tidak membatalkan hasil grep branch. Jangan ikut men-stage brief ini dalam bentuk sekarang. |

Grep independen atas 20 Markdown dalam diff branch tidak menemukan sisa
path mesin owner di working tree. Scan terpisah atas 35 Markdown tracked
menemukan path lama hanya di `docs/plans/rename-v2-echo-review-1.md`
(baris 22, 53, 79, 99, 119), yang memang dikecualikan dan tidak berubah.
Hit nama di `README.md:154` adalah atribusi, bukan path. Laporan aktual
mengelompokkan pengecualian dalam tiga butir, bukan tujuh bullet: `$TEMP`
tidak mengikat ke mesin owner, meski butuh variabel yang sudah diset;
`/tmp/` yang tersisa adalah scratch POSIX generik; `AGENTS.md` repo tidak
punya hit path mesin.

Hitungan 144 baris sebelum, 0 sesudah terkonfirmasi. Perbandingan setelah
normalisasi path tidak menemukan kata, angka, putusan, kutipan non-path,
atau urutan yang berubah. Tabel report amandemen tetap punya 185 baris
tabel, dengan posisi dan jumlah pemisah yang sama. Delta tracked hanya
menyentuh 12 Markdown dalam scope; `src/`, `tests/`, dan `Cargo.*` tidak
berubah. `cargo test` tidak dijalankan.

Status laporan cadence: DONE (sebagaimana tertulis di laporan).

Gate verdict: FAIL. Ditindaklanjuti lewat Delta PATH-2.

## Re-review PATH-2 (2026-12-09)

Teks review di bawah ditulis controller menyalin response echo fresh
(independen, bukan instans cadence dan bukan reviewer PATH-1).

| Severity | Lokasi | Bukti |
|---|---|---|
| Important, tertutup | `docs/plans/crates-phase2/report-cadence-amend1.md:815-825` | `cd <repo compiler>` sudah diganti komentar yang menyuruh pembaca mulai dari akar repo. Blok "Perintah persis" diekstrak dan dijalankan `bash -n`: exit 0. Perintah repro-nya sendiri tidak dijalankan. |
| Important, tertutup | `docs/plans/crates-phase2/brief-cadence-amend1.md:59-62`, `docs/plans/crates-phase2/brief-cadence-crates-phase2.md:23-28`, `docs/plans/rename-v3/brief-cadence-rename-v3.md:28-35` | Semua 12 referensi yang disebut di PATH-2, termasuk `src/validator/schema.rs`, `src/export/`, dan `tests/fixtures/rename-v2/`, sekarang pakai slash maju. |
| Minor, tertutup | `docs/plans/rename-v3/brief-echo-rename-v3.md:1-2`, `docs/plans/rename-v3/report-cadence.md:4-5` | `repo compiler` sudah utuh di satu baris di kedua lokasi. Scan teks mentah tidak menemukan frasa itu terbelah lagi. |
| Minor, tertutup | `docs/plans/rename-v3/brief-cadence-path-cleanup.md:7-8,19-31,40-42` | Brief masih untracked, tapi alasan, pemetaan, dan catatan vault sudah tidak memuat path mesin owner. Menulis ulang daftar "Cari sendiri" sebagai deskripsi pola wajar untuk menutup kebocoran di brief. Konsekuensinya pembaca perlu merakit pola grep sendiri. |
| Minor | `docs/plans/rename-v3/report-cadence.md:228,329-335,563-567` | Kutipan panic jujur: diff menunjukkan hanya separator yang berubah, dan PATH-2 mengakuinya. Bisa diterima sebagai cuplikan yang dinormalisasi, tapi reviewer lebih pilih output asli karena path-nya sudah relatif dan bloknya disajikan sebagai bukti. Kalau tetap dinormalisasi, beri label di dekat kutipan. Klaim bahwa sisa backslash hanya escape dan regex juga terlalu luas: cuplikan lama di baris 228 masih memakai separator Windows setelah elipsis. |
| Minor | `docs/plans/rename-v3/report-cadence.md:593-596` | Hitungan yang benar 21 Markdown: 20 dari diff branch, ditambah 1 brief untracked. Grep independen atas semua 21 file tetap 0 untuk seluruh pola. |

Dibanding `9672a7d`, tidak ditemukan perubahan tak terjelaskan pada kata,
angka, putusan, atau kutipan non-path, maupun baris rusak atau placeholder
sudut baru di blok shell. `git diff --check` lulus. Delta working tree hanya
menyentuh 13 Markdown tracked dan satu brief untracked; `src/`, `tests/`,
dan `Cargo.*` tidak berubah. `cargo test` tidak dijalankan.

Status laporan cadence: DONE.

Gate verdict: PASS (dua Minor terbuka, keduanya di laporan implementer:
kutipan output yang dinormalisasi belum beri label, dan satu kalimat klaim
sisa backslash terlalu luas).
