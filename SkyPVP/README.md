# SkyPVP (Android)
- world.rs: yüzen adalar, doku mesh'leri
- sky.rs: gün batımı gökyüzü (shader yok)
- touch.rs: ileri, zıpla, kamera, duraklat; sürükleyerek bakış
- main.rs, player.rs, block.rs: entegrasyon
- assets/: grass, dirt, stone

## Derleme
GitHub'a yükle > Actions > APK > Artifacts içinden indir.
Yerelde: `docker run --rm -v "$PWD":/root/src -w /root/src notfl3/cargo-apk cargo quad-apk build`
