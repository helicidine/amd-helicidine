# Sizes VIctory's helper threads and memory budgets to this PC (CPU threads, RAM, VRAM).
# Prints "set NAME=value" lines; the launchers run it with  for /f ... do %%L
# Thresholds follow measured results where there are any (LibsMQG fork docs: 8/3/3 threads from
# 24 logical processors, 4/3/3 from 16); the rest scale by the same rule and are not measured.
$ErrorActionPreference = 'SilentlyContinue'
$threads = [Environment]::ProcessorCount
$ramGB = [math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB)
# Dedicated VRAM of the biggest GPU (registry: WMI AdapterRAM caps at 4 GB).
$vramGB = 0
Get-ItemProperty 'HKLM:\SYSTEM\ControlSet001\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0*' |
    ForEach-Object {
        $q = $_.'HardwareInformation.qwMemorySize'
        if ($q) { $gb = [math]::Round([double]$q / 1GB); if ($gb -gt $vramGB) { $vramGB = $gb } }
    }
if ($vramGB -eq 0) { $vramGB = 8 }

# Our list-translating / compare / landing threads: leave the title's own threads room.
if ($threads -ge 24)     { $thin, $under, $land = 8, 3, 3 }
elseif ($threads -ge 16) { $thin, $under, $land = 4, 3, 3 }
elseif ($threads -ge 12) { $thin, $under, $land = 3, 2, 2 }
elseif ($threads -ge 8)  { $thin, $under, $land = 2, 1, 1 }
else                     { $thin, $under, $land = 1, 1, 1 }

# Title memory used in place (locked into RAM) and loose window copies.
if ($ramGB -ge 30)     { $inplace, $window = 3072, 768 }
elseif ($ramGB -ge 15) { $inplace, $window = 1024, 384 }
else                   { $inplace, $window = 512, 256 }

"set VICTORY_THIN_THREADS=$thin"
"set VICTORY_UNDER_THREADS=$under"
"set VICTORY_LAND_THREADS=$land"
"set VICTORY_INPLACE_MB=$inplace"
"set VICTORY_WINDOW_BUDGET_MB=$window"
# VRAM: 16 GB+ cards keep small buffer copies on the card (measured fast on the 9070 XT);
# smaller cards keep the build's own VRAM-scaled defaults (16 MB / 512 MB on <= 12 GB)
# and cap textures so VRAM does not overflow into system RAM (stutter).
if ($vramGB -ge 15)     { "set VICTORY_CARD_BUFFERS_MIN_MB=1" }
elseif ($vramGB -ge 11) { "set VICTORY_TEXTURE_MAX=2048" }
else                    { "set VICTORY_TEXTURE_MAX=1024"; "set VICTORY_CARD_BUFFERS_MB=384" }
# 16 GB RAM or less: the residency manager trims before the PC pages.
if ($ramGB -le 16) { "set VICTORY_RESIDENCY=1" }
"set VICTORY_AUTOTUNE_INFO=$threads threads, $ramGB GB RAM, $vramGB GB VRAM"
