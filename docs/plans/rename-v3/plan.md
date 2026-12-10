# Plan: rename v3 (chain-closure rename, atomic)

**Status:** disetujui owner 2026-12-06; gate PASS siklus 3/3
**Tanggal:** 2026-12-05
**Basis:** `origin/main` @ `c186584` (sudah berisi rename v2 @ `f4c700c`)
**Arc:** 1 dari 2. Arc 2 = `docs/crates-phase2-design.md`

## Masalah

Rename v2 memproses satu entity per invocation. Di master-codex, rename nama
container mengubah ID semua descendant (ID = `package.nama-lokal`, dan package
file descendant memuat nama container), tapi tool tidak melihatnya. Tiga gap:

| Gap | Gejala | Akar (src/rename.rs @ main) |
|---|---|---|
| A | Package header file descendant tidak di-rewrite; validate merah sampai surgery manual | `simulate()` hanya memetakan ID/refs/include; `Instance.package` tidak punya span; import hanya di-refuse |
| B | File/folder rename skip diam; filename stale, validate tetap hijau | `plan_path_renames` hanya memindai parent chain file entity + satu sibling folder; beberapa jalur `continue`/`return` tanpa laporan |
| C | Bare refs di `passages [...]` ke child yang ikut pindah tidak di-rewrite; tool refuse, batch terblok | Refs ke descendant tidak dipetakan karena closure tidak dimodelkan |

Bukti empiris: commit `7ea2014` di master-codex, 133 header package ditulis
manual untuk 15 chain.

## Keputusan yang butuh approval owner

1. **Chain-closure sebagai semantik rename.** Satu `vdl rename OLD NEW`
   memetakan OLD dan semua ID berawalan `OLD + "."` (batas titik). Ini
   perubahan perilaku dari v2 (satu entity). Dry-run mencetak tabel pemetaan
   ID lama ke baru sebagai alat review sebelum `--write`.
2. **Basis branch:** `feature/rename-v3` dari `origin/main`. Tanpa port manual.
3. **Import rewrite masuk scope:** `import <chain>.x.*` dan
   `import <chain>.x as alias` ikut di-rewrite; alias dan refs lewat alias
   tidak disentuh.
4. **Bentuk referensi dipertahankan** (aturan v2): quoted tetap quoted,
   dotted tetap dotted, bare tetap bare. Refs bare ke descendant yang nama
   lokalnya tidak berubah tidak disentuh sama sekali.
5. **Gap B ditutup lewat coverage accounting, bukan tebakan repro.** Lihat
   "Pendekatan Gap B" di bawah. Repro gagal duluan tetap wajib.

## Desain

- **Closure dan mapping.** `closure(old)` = entity dengan ID == OLD atau
  berawalan `OLD.`. `map_id(id)` mengganti prefix. Satu fungsi mapping dipakai
  di semua tempat (ID, refs, inline refs, include, package, import).
- **Simulate lengkap.** Model simulasi memetakan juga `package` dan target
  `import`, sehingga semua pemeriksaan resolusi dihitung di model pasca-rename.
- **Span package.** Parser mencatat span header package per file (pola sama
  dengan `id_span` dan `ref_spans`).
- **Guard v2 tetap:** deklarasi head tetap lokal, NEW harus di bawah package
  parent yang sama, kolisi case-insensitive, invariansi jumlah entity,
  validate hijau setelah write, order-shift report.
- **Guard baru:** setiap ID hasil mapping tidak boleh menabrak entity di luar
  closure; bare ref ke anggota closure harus menyelesaikan ke target yang
  sama di model simulasi, kalau tidak = refuse dengan pesan actionable.

### Pendekatan Gap B

Akar pasti dari skip diam belum direproduksi dari pembacaan kode. Yang pasti
dari kode: cakupan pemindaian path sempit dan ada jalar senyap. Karena itu
perbaikannya membuat skip mustahil tersembunyi:

1. Repro gagal duluan. Hipotesis yang diuji: (H1) container file tidak
   bernama `<id-lokal>.vdl` sehingga sibling folder tidak dipindai;
   (H2) folder bernama segmen lama di kedalaman lain tidak dipindai;
   (H3) `collect_include_edits` senyap saat lex gagal atau offset tidak
   ketemu. Kalau tidak ada yang reproduksi, laporkan sebagai temuan, jangan
   direkayasa.
2. **PathMap terpusat**, dihitung penuh sebelum eksekusi. `apply()` hanya
   membaca dari situ. Move dijalankan folder dangkal dulu, lalu file. Sumber
   hilang atau tujuan sudah ada = error keras dengan path-nya.
3. **Audit setelah apply:** setiap tujuan di PathMap wajib ada; folder di
   dalam project yang bernama segmen lama tetapi tidak dipetakan =
   warning eksplisit (bukan senyap, bukan refusal, karena compiler
   name-blind).
4. **Audit model setelah reload:** tidak ada entity ber-ID lama, re-plan
   untuk OLD gagal dengan "entity not found".

## Acceptance

- Test baru per gap hijau (daftar di brief), test suite rename v2 yang sudah
  ada di main (17 test) tetap hijau.
- `cargo test` penuh hijau.
- Fixture meniru layout master-codex: container di folder parent, anak di
  folder bernama container, pasangan `.passages.vdl`, `passages [...]`
  campuran bare refs + `prose { ... }`.
- Guard `renaming_types_needs_no_rust_change` tetap hijau (tanpa kosakata
  domain di `src/`).
- Dokumentasi ikut: `docs/cli.md`, `docs/ROADMAP.md`, `AGENTS.md`.

## Risiko

| Risiko | Mitigasi |
|---|---|
| Satu perintah menggeser puluhan ID | Tabel pemetaan di dry-run; tanpa `--write` tidak ada yang ditulis |
| Refs bare jadi ambigu setelah package berubah | Guard resolusi di model simulasi, refuse dengan lokasi file:baris |
| File campuran (entity quoted full-ID di file yang headernya di-rewrite) | Keputusan (diadjudikasi, siklus 3): descendant yang dideklarasi dengan ejaan quoted atau dotted full-ID di-REFUSE. Menjaga ejaan apa adanya akan membiarkan ID lama bertahan sampai setelah tulisan, dan mengubah ejaannya berarti mengubah deklarasi yang tidak berubah ID lokalnya. Refuse sebelum tulis dengan pesan actionable; hanya deklarasi head yang di-rewrite |
| Half-written saat gagal move | Plan-then-write: semua edit dan cek selesai sebelum tulisan pertama; error move dilaporkan dengan daftar path |

## Out of scope

- Lint atau rule "tanpa full-ID di includes/passages" (konvensi penulisan,
  ditangani terpisah di master-codex).
- Rename massal lintas chain dalam satu perintah.
- Arc 2 (crates fase 2 design).
