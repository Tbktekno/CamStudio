# CamStudio 1.0 • Linux Mint 22.x, 64 bit Intel/AMD

Gunakan sesi Cinnamon X11. Cek dengan `echo "$XDG_SESSION_TYPE"` yang seharusnya menampilkan x11. Wayland belum didukung. Dari terminal di folder unduhan jalankan

    sudo apt install ./camstudio_1.0.0_amd64.deb

Buka CamStudio dari menu aplikasi atau ketik `camstudio`. Hapus dengan `sudo apt remove camstudio`. Pengaturan pribadi dan video tetap tersimpan.

## Penggunaan

1. Tentukan mode layar penuh atau area. Untuk area, seret mouse lewat tombol pemilih atau isi koordinat dari pojok kiri atas dalam piksel. Ukuran dibulatkan ke bawah ke bilangan genap. Untuk skala HiDPI gunakan skala 100% jika area bergeser.
2. Mulai dengan libx264, ultrafast, CRF 23, 30 FPS, MP4. CRF kecil meningkatkan kualitas dan ukuran. Jika CPU berat, turunkan FPS atau lebar hasil. Preset CPU tidak memengaruhi NVENC. NVENC memerlukan GPU dan driver NVIDIA yang kompatibel. FPS adalah target.
3. Suara sistem, mikrofon dan webcam awalnya mati. Aktifkan sesuai kebutuhan. Sumber auto memakai monitor output default dan input default PulseAudio atau PipeWire Pulse. Untuk sumber khusus lihat `pactl list short sources`, salin nama kolom kedua. Keduanya dicampur ke satu trek AAC. Mulai dengan volume 50% per sumber untuk menghindari distorsi. Kamera memakai V4L2, misalnya /dev/video0. Tutup aplikasi lain yang memakai kamera.
4. Pilih folder di Umum, default ~/Videos/CamStudio. Stop otomatis memakai waktu aktif dalam detik, maksimal 86400. Simpan sebelum menutup. Gunakan tombol fungsi yang berbeda atau pilih Mati. Pintasan global X11 dipantau berkala, tekan sekitar 0,2 detik. Tombol juga diterima aplikasi lain.
5. F12 mulai/stop, F11 jeda/lanjut, F10 foto. Foto menangkap area layar asli termasuk kursor bila aktif, tanpa overlay webcam. Panel mini selalu di atas dan dapat ikut terekam. Pindahkan ke luar area atau tutup jendela utama ke tray sebelum memakai F12. Klik kiri ikon tray untuk membuka, klik kanan untuk menu. Jika ikon tidak tertanam, periksa applet System Tray Cinnamon. Tanpa tray, menutup jendela utama saat merekam membuka mini dan saat diam keluar.
6. Stop menggabungkan segmen MKV tanpa encoding ulang. Tunggu hingga selesai. Sediakan ruang setidaknya dua kali ukuran video. Jika terputus, periksa berkas part di folder hasil. Log FFmpeg terakhir tersedia di ~/.config/camstudio/settings.log dan konfigurasi di ~/.config/camstudio/settings. Bila gagal, coba libx264 tanpa kamera/audio lebih dahulu.

## Build lokal

Kode aplikasi Rust edisi 2021 tanpa crate eksternal. GTK 3, GLib dan Xlib diakses melalui FFI. FFmpeg, slop, pactl, date dan xdg-open dijalankan sebagai proses sistem.

    sudo apt install cargo rustc build-essential libgtk-3-0t64 libx11-6 ffmpeg slop pulseaudio-utils xdg-utils
    cargo build --release --locked
    ./target/release/camstudio

Diuji dengan Rust 1.85 di Debian 13 Xvfb, H.264 MP4 layar penuh dan MKV area termasuk jeda, lanjut, stop, foto PNG serta panel mini. Opsi --test-record memulai rekaman sungguhan dan foto otomatis selama sekitar 9 detik, gunakan hanya di desktop uji kosong. Belum diuji langsung di Mint, termasuk tray, hotkey fisik, pemilih mouse, perangkat audio, kamera, NVENC dan HEVC. Belum ada perekaman khusus game, anotasi langsung, penjadwalan kalender atau dukungan Wayland.
