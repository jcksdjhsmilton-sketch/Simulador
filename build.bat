@echo off
setlocal enabledelayedexpansion

cd rust
cargo build --release
if errorlevel 1 exit /b 1
cd ..

mkdir dist
copy rust\target\release\simulador.dll dist\simulador.dll >nul
copy rust\target\release\simulador_micro.dll dist\simulador_micro.dll >nul
xcopy godot dist /E /I /Y >nul

echo [preset.0] > godot\export_presets.cfg
echo name="Windows Desktop" >> godot\export_presets.cfg
echo platform="Windows Desktop" >> godot\export_presets.cfg
echo runnable=true >> godot\export_presets.cfg
echo advanced_options=false >> godot\export_presets.cfg
echo dedicated_server=false >> godot\export_presets.cfg
echo custom_features="" >> godot\export_presets.cfg
echo export_filter="all_resources" >> godot\export_presets.cfg
echo include_filter="" >> godot\export_presets.cfg
echo exclude_filter="" >> godot\export_presets.cfg
echo export_path="../dist/Simulador.exe" >> godot\export_presets.cfg
echo encryption_include_filters="" >> godot\export_presets.cfg
echo encryption_exclude_filters="" >> godot\export_presets.cfg
echo encrypt_pck=false >> godot\export_presets.cfg
echo encrypt_directory=false >> godot\export_presets.cfg
echo script_export_mode=2 >> godot\export_presets.cfg
echo. >> godot\export_presets.cfg
echo [preset.0.options] >> godot\export_presets.cfg
echo custom_template/debug="" >> godot\export_presets.cfg
echo custom_template/release="" >> godot\export_presets.cfg
echo debug/export_console_wrapper=0 >> godot\export_presets.cfg
echo binary_format/embed_pck=true >> godot\export_presets.cfg
echo binary_format/architecture="x86_64" >> godot\export_presets.cfg
echo application/modify_resources=true >> godot\export_presets.cfg
echo application/icon="" >> godot\export_presets.cfg
echo application/console_wrapper_icon="" >> godot\export_presets.cfg
echo application/icon_interpolation=4 >> godot\export_presets.cfg
echo application/file_version="1.8.0.0" >> godot\export_presets.cfg
echo application/product_version="1.8.0.0" >> godot\export_presets.cfg
echo application/company_name="Simulador" >> godot\export_presets.cfg
echo application/product_name="Simulador" >> godot\export_presets.cfg
echo application/file_description="Simulador de vida por seed" >> godot\export_presets.cfg
echo application/copyright="" >> godot\export_presets.cfg
echo application/trademarks="" >> godot\export_presets.cfg
echo application/export_angle=0 >> godot\export_presets.cfg
echo application/export_d3d12=0 >> godot\export_presets.cfg
echo application/d3d12_agility_sdk_multiarch=true >> godot\export_presets.cfg
echo ssh_remote_deploy/enabled=false >> godot\export_presets.cfg
echo. >> godot\export_presets.cfg

godot --headless --path godot --export-release "Windows Desktop" ..\dist\Simulador.exe
if errorlevel 1 exit /b 1

if not exist dist\Simulador.exe exit /b 1

cd dist
powershell Compress-Archive -Path * -DestinationPath ..\Simulador-win64.zip -Force
cd ..
echo BUILD OK
