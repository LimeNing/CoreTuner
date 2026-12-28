# Unpark CPU: investigación y plan

## 1. Qué es el core parking
Windows "aparca" (pone en sueño profundo C-state) núcleos lógicos inactivos para ahorrar energía. Al subir la carga hay que "desaparcarlos", lo que añade latencia (microsegundos a ms). Desaparcar = mantener todos los núcleos activos. Ayuda en latencia/frametime y cargas con hilos que despiertan a ráfagas; no sube el rendimiento sostenido ni los FPS medios por sí solo.

## 2. Cómo se controla (lo que hay que implementar)
Ajuste oculto del plan de energía, subgrupo Processor (`54533251-82be-4824-96c1-47b60b740d00`):

| Ajuste | Alias | GUID | Efecto |
|---|---|---|---|
| Núcleos mínimos aparcados | `CPMINCORES` | `0cc5b647-c1df-4637-891a-dec35c318583` | 100 = parking desactivado, 0 = máximo parking |
| Ídem, 2ª clase (E-cores híbridos) | `CPMINCORES1` | `0cc5b647-c1df-4637-891a-dec35c318584` | igual |
| Núcleos máximos | `CPMAXCORES` | `ea062031-0e34-4ff1-9b6d-eb1059334028` | |
| Estado mín./máx. del procesador | `PROCTHROTTLEMIN/MAX` | `893dee8e-2bef-41e0-89c6-b55d0929964c` / `bc5038f7-23e0-4960-96da-33abaf5935ec` | |
| Latencias / umbrales de parking | `CPINCREASETIME`, `CPDECREASETIME`, `SOFTPARKLATENCY`, `CPHEADROOM`, `CPCONCURRENCY` | ver docs MS | afinado fino |
| Boost mode / EPP | `PERFBOOSTMODE`, `PERFEPP` | | frecuencia/energía |

Mecanismo: `powercfg /attributes SUB_PROCESSOR <guid> -ATTRIB_HIDE` (mostrar), `powercfg /setacvalueindex|/setdcvalueindex SCHEME_CURRENT SUB_PROCESSOR CPMINCORES 100`, `powercfg /setactive SCHEME_CURRENT`. Equivalente por API: `PowerWriteACValueIndex/DCValueIndex`, `PowerSetActiveScheme`, `PowerReadACValueIndex` (powrprof.dll). Requiere admin. Los cambios se aplican sin reiniciar. Nota: el registro (`HKLM\...\PowerSettings\...\ValueMax`, `Attributes`) es un método antiguo y las guías se contradicen; usar powercfg/API.

Limitaciones conocidas:
- Windows no permite elegir qué núcleos concretos aparcar (solo porcentaje por clase).
- Windows 11 con CPU híbrido (Intel 12ª+): scheduler propio (Thread Director) que no se desactiva; el control por clase P/E es limitado.
- Cambiar de plan, actualizaciones de Windows, OEM tools o modo "Game Mode" pueden revertir el ajuste: hay que vigilarlo.
- Modern Standby / portátiles: desaparcar sube consumo y temperatura.

## 3. Competencia
- **ParkControl (Bitsum)**: gratis/Pro. Parking + escalado de frecuencia por AC/DC, icono de bandeja con estado en tiempo real, notificaciones al cambiar de plan, plan "Bitsum Highest Performance". Sin control por núcleo. UI anticuada.
- **Process Lasso (Bitsum)**: afinidad, prioridades, cambio automático de plan por proceso.
- **QuickCPU (Coderbag)**: parking, EPP, ajustes para plan heterogéneo (híbridos).
- **CPU Parking Disabler (PowerShell Gallery)**: script, pone CPMINCORES/CPMINCORES1=100.
- Guías manuales con `powercfg` o regedit.

Hueco de mercado: una app ligera, moderna, con perfiles automáticos por juego/aplicación, comprobación de "¿se ha revertido?" y verificación real del parking.

## 4. Producto propuesto
**Principios:** arranque <1 s, <20 MB RAM en bandeja, un clic para el 90 % de usuarios.

**MVP (v0.1)**
1. Detectar CPU (núcleos físicos/lógicos, híbrido o no, clases de eficiencia vía `GetLogicalProcessorInformationEx`).
2. Leer estado actual de parking/EPP/min-max para plan activo (AC y DC).
3. Interruptor grande "Unpark: ON/OFF" (CPMINCORES y CPMINCORES1 = 100 / valor original), aplica al instante.
4. Copia de seguridad de los valores originales + botón "Restaurar".
5. Pedir elevación UAC solo al aplicar.

**v0.2**
6. Vista en vivo por núcleo (parked / activo / frecuencia / uso) con gráfico — contadores PDH `% Processor Utility`, y estado de parking vía `CallNntPowerInformation(ProcessorInformation)`.
7. Sliders avanzados: min/max estado, EPP, boost mode, tiempos de parking; AC/DC separados.
8. Bandeja del sistema, inicio con Windows, notificaciones.

**v0.3**
9. Perfiles (Máximo rendimiento / Equilibrado / Ahorro / Personalizado) y reglas automáticas por proceso (p. ej. al abrir un juego → perfil Rendimiento).
10. Guardián: servicio/tarea que detecta si Windows revierte el ajuste y lo reaplica.
11. Plan de energía propio (duplicar el activo en vez de modificarlo) para no tocar el del usuario.
12. Exportar/importar perfiles; CLI (`unpark.exe --on|--off|--status`) para scripts.

**Fuera de alcance (por ahora):** afinidad por núcleo, overclock/undervolt, telemetría.

## 5. Stack recomendado
- **Tauri 2 (Rust + UI web)**: binario ~5-10 MB, bajo consumo, UI moderna (Svelte/React + Tailwind, tema oscuro/claro, animaciones). Rust llama a `powrprof` (crate `windows`) directamente, sin lanzar procesos.
- Alternativa: **C# .NET 8 + WinUI 3** (más nativo Windows 11, pero instalador y arranque más pesados) o WPF.
- Elevación: manifiesto `requireAdministrator` solo para el helper; UI normal. Para el guardián: tarea programada o servicio pequeño.
- Instalador: MSI/NSIS de Tauri + versión portable. Firma de código para evitar SmartScreen.

## 6. Arquitectura
```
UI (Svelte)  <--IPC-->  Core Rust
                         |- power.rs   (powrprof: leer/escribir/unhide/restaurar)
                         |- cpu.rs     (topología, clases, PDH, estado de parking)
                         |- profiles.rs(JSON en %APPDATA%, reglas por proceso)
                         |- guard.rs   (suscripción a cambios de plan: PowerSettingRegisterNotification)
```

## 7. Pruebas y riesgos
- Verificar con `powercfg /query`, Monitor de recursos y PDH que los núcleos realmente dejan de aparcarse.
- Tests unitarios sobre lectura/escritura/restauración de valores en un plan duplicado temporal.
- Probar en: Intel híbrido, Intel clásico, AMD Ryzen, portátil con batería.
- Riesgos: valores mal restaurados (mitigar con backup JSON), antivirus marcando el exe (firmar), diferencias de Windows 10 vs 11, OEM que reaplican su plan.

## 8. Hitos
1. Prototipo CLI en Rust que lea/escriba CPMINCORES (1-2 días).
2. UI MVP con interruptor y restaurar (2-3 días).
3. Vista en vivo + ajustes avanzados + bandeja (1 semana).
4. Perfiles, reglas, guardián, instalador firmado (1-2 semanas).

## Fuentes
- https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/options-for-core-parking-cpmincores
- https://learn.microsoft.com/en-us/windows-hardware/customize/power-settings/static-configuration-options-for-core-parking
- https://learn.microsoft.com/en-us/archive/blogs/klince/tweaking-cpu-core-parking
- https://bitsum.com/parkcontrol/
- https://community.bitsum.com/forum/index.php?msg=75086
- https://coderbag.com/product/quickcpu/docs/general-performance-settings
- https://www.powershellgallery.com/packages/cpu-parking-disabler/
