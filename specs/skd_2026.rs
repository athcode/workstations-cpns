//! Referensi konstanta regulasi SKD CPNS 2026 (KepmenPANRB No. 674/2026).
//! Kode sumber aplikasi utama dikelola pada repositori privat.

/// Jumlah total butir soal pada satu sesi SKD penuh.
pub const TOTAL_SOAL: usize = 110;

/// Durasi pengerjaan standar untuk formasi umum dan khusus (non-netra).
pub const DURASI_UMUM_MENIT: u32 = 100;

/// Durasi pengerjaan khusus bagi peserta penyandang disabilitas sensorik netra.
pub const DURASI_DISABILITAS_NETRA_MENIT: u32 = 130;

/// Komposisi soal dan ambang batas (passing grade) Formasi Umum.
pub const TWK_JUMLAH: usize = 30;
pub const TWK_PASSING_GRADE_UMUM: u32 = 65;

pub const TIU_JUMLAH: usize = 35;
pub const TIU_PASSING_GRADE_UMUM: u32 = 80;

pub const TKP_JUMLAH: usize = 45;
pub const TKP_PASSING_GRADE_UMUM: u32 = 166;

/// Ambang batas Formasi Khusus: Cum Laude / Diaspora.
pub const CUMLAUDE_TOTAL_MIN: u32 = 311;
pub const CUMLAUDE_TIU_MIN: u32 = 85;

/// Ambang batas Formasi Khusus: Disabilitas / Putra-Putri Papua.
pub const DISABILITAS_PAPUA_TOTAL_MIN: u32 = 286;
pub const DISABILITAS_PAPUA_TIU_MIN: u32 = 60;

/// Parameter mode simulasi ringkas (Mini SKD) untuk latihan cepat.
pub const MINI_SKD_TOTAL_SOAL: usize = 33;
pub const MINI_SKD_DURASI_MENIT: u32 = 30;
pub const MINI_SKD_TWK_JUMLAH: usize = 9;
pub const MINI_SKD_TIU_JUMLAH: usize = 11;
pub const MINI_SKD_TKP_JUMLAH: usize = 13;
