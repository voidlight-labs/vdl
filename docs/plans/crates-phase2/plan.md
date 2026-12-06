# Plan: crates fase 2 (design decision record)

**Status:** disetujui owner 2026-12-06; gate FAIL siklus 3/3; exception 4/4 disetujui owner 2026-12-06 dan sudah dijalankan: K1, K2 tertutup, satu celah sejenis tersisa (L1); selesai, sisa dilaporkan ke owner (Arc 2 jalan
setelah gate Arc 1 selesai)
**Tanggal:** 2026-12-06
**Basis:** `origin/main` @ `c186584`; Arc 1 (rename v3) gate PASS di working
tree `feature/rename-v3`
**Deliverable:** `docs/crates-phase2-design.md`

## Sifat arc

Design discussion, bukan implementasi. Tidak ada kode compiler yang berubah.
Deliverable = satu design decision record: enam decision points, masing-masing
dengan opsi, trade-off, dan rekomendasi. Keputusan akhir tetap di owner.

## Decision points wajib

1. Manifest shape: `module.toml` per module vs perluasan `vdl.toml` terpusat.
2. Mapping module ke package namespace (module `divine-alignment` vs package
   `soul.alignment.*`).
3. Semver untuk knowledge: apa yang dihitung breaking (rename ID pasti;
   tambah entity? ubah body? ubah passage?).
4. Dependency resolution two-phase (validate per module, lalu cross-module
   vs declared deps), minimum version.
5. Build target ownership: `[[build.markdown]]` pindah ke module atau tetap
   terpusat.
6. Consumer story: framework eksternal yang depend ke module dalil/axiom.

## Prinsip yang sudah diputuskan sebelum arc ini (input, bukan dibuka ulang)

- Module diperlakukan seperti crate: manifest per module jadi home metadata
  governance (name, version, dependencies).
- ID namespace = public API contract; rename = major bump.
- Non-canonical module tidak bisa jadi dependency.
- Struktur folder sudah co-location: `axiom/`, `divine-alignment/<layer>/`,
  `human-os/<section>/`, `dalil/` (registry numerik).
- Rename v3 (Arc 1) = prefix-closure; relevan untuk definisi breaking.

## Metode

- Grounding ke kode nyata: loader, manifest `vdl.toml` dan normalisasiinya,
  compose/build plan, export. Setiap rekomendasi menyebut bagian kode atau
  dokumen yang jadi dasarnya.
- Justifikasi 3-tier per rekomendasi: performance, maintainability, context
  fit.
- Tiap decision point menutup dengan rekomendasi + pertanyaan terbuka untuk
  owner (kalau ada).
- Bahasa Inggris, gaya sama dengan `docs/architecture.md`.

## Acceptance

- Enam decision points lengkap; tidak ada yang hanya berisi satu opsi.
- Trade-off disebut dua arah (yang didapat dan yang dibayar).
- Tidak ada klaim perilaku compiler yang tidak cocok dengan kode di
  `origin/main`; referensi kode berupa path.
- Ditandai jelas mana rekomendasi (usulan) dan mana keputusan owner.

## Out of scope

- Implementasi compiler apa pun.
- Perubahan di master-codex.
- Menetapkan keputusan: dokumen berstatus proposal.

## Rute

Cadence (instans fresh, riset + draft) -> Echo (review kelengkapan dan
akurasi, bukan keputusan) -> controller laporkan ke owner.
