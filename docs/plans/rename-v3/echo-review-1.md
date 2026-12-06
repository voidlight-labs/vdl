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
