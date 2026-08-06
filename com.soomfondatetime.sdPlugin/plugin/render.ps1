param(
  [Parameter(Mandatory=$true)][string]$Time,
  [string]$AmPm = '',
  [Parameter(Mandatory=$true)][string]$Date,
  [Parameter(Mandatory=$true)][string]$Weekday,
  [Parameter(Mandatory=$true)][string]$BasePath,
  [Parameter(Mandatory=$true)][string]$OutPath
)
Add-Type -AssemblyName System.Drawing

$src = [System.Drawing.Image]::FromFile($BasePath)
$bmp = New-Object System.Drawing.Bitmap $src
$src.Dispose()

$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$g.TextRenderingHint = [System.Drawing.Text.TextRenderingHint]::AntiAliasGridFit

$W = $bmp.Width
$H = $bmp.Height

# Centered layout for every text band; a left-aligned variant for the
# time/AM-PM composite below (both vertically centered).
$fmt = New-Object System.Drawing.StringFormat
$fmt.Alignment = [System.Drawing.StringAlignment]::Center
$fmt.LineAlignment = [System.Drawing.StringAlignment]::Center
$fmtLeft = New-Object System.Drawing.StringFormat
$fmtLeft.Alignment = [System.Drawing.StringAlignment]::Near
$fmtLeft.LineAlignment = [System.Drawing.StringAlignment]::Center

# Three lines, matching the reference look: big time on top, "Aug 6" in the
# middle, full weekday name at the bottom — text filling the key.
# Note: font sizes are in points (64pt ~= 85px at 96dpi) while bands and
# MeasureString results are pixels; each line's fit loop normalizes the
# mismatch by measuring actual pixel width against its width budget.

# Fits a bold Segoe UI font so $Text fits within $MaxWidth (pixels).
function Get-FitFont([System.Drawing.Graphics]$g, [string]$Text, [int]$StartSize, [double]$MaxWidth) {
  $size = $StartSize
  $font = $null
  while ($true) {
    if ($font) { $font.Dispose() }
    $font = New-Object System.Drawing.Font("Segoe UI", $size, [System.Drawing.FontStyle]::Bold)
    if ($g.MeasureString($Text, $font).Width -le $MaxWidth -or $size -le 14) { break }
    $size -= 2
  }
  return $font
}

# --- Line 1: time, the star of the key (AM/PM as a small dim badge) ---
$timeSize = 60
$timeFont = $null
while ($true) {
  if ($timeFont) { $timeFont.Dispose() }
  $timeFont = New-Object System.Drawing.Font("Segoe UI", $timeSize, [System.Drawing.FontStyle]::Bold)
  $timeW = $g.MeasureString($Time, $timeFont).Width
  $ampmW = 0
  if ($AmPm) {
    $ampmFont = New-Object System.Drawing.Font("Segoe UI", [int]($timeSize * 0.42), [System.Drawing.FontStyle]::Bold)
    $ampmW = $g.MeasureString($AmPm, $ampmFont).Width
    $ampmFont.Dispose()
  }
  if (($timeW + $ampmW) -le ($W * 0.96) -or $timeSize -le 18) { break }
  $timeSize -= 2
}

$timeBand = New-Object System.Drawing.RectangleF 0, ($H * 0.20), $W, ($H * 0.32)
$timeBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 245, 245, 245))
$g.DrawString($Time, $timeFont, $timeBrush, $timeBand, $fmt)

if ($AmPm) {
  $timeW = $g.MeasureString($Time, $timeFont).Width
  $ampmFont = New-Object System.Drawing.Font("Segoe UI", [int]($timeSize * 0.42), [System.Drawing.FontStyle]::Bold)
  $ampmW = $g.MeasureString($AmPm, $ampmFont).Width
  $ampmBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 196, 202, 212))
  $gap = 4
  $compositeW = $timeW + $gap + $ampmW
  $leftX = ($W - $compositeW) / 2
  $timeLeftBand = New-Object System.Drawing.RectangleF $leftX, ($H * 0.20), $timeW, ($H * 0.32)
  $g.DrawString($Time, $timeFont, $timeBrush, $timeLeftBand, $fmtLeft)
  $ampmBand = New-Object System.Drawing.RectangleF ($leftX + $timeW + $gap), ($H * 0.20), ($ampmW + 2), ($H * 0.32)
  $g.DrawString($AmPm, $ampmFont, $ampmBrush, $ampmBand, $fmtLeft)
  $ampmFont.Dispose(); $ampmBrush.Dispose()
}

# --- Line 2: date, e.g. "Aug 6" (clearly secondary to the time) ---
$dateFont = Get-FitFont $g $Date 26 ($W * 0.92)
$dateBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 220, 222, 226))
$dateBand = New-Object System.Drawing.RectangleF 0, ($H * 0.50), $W, ($H * 0.16)
$g.DrawString($Date, $dateFont, $dateBrush, $dateBand, $fmt)

# --- Line 3: full weekday name, e.g. "Thursday" (slightly dimmer) ---
$weekdayFont = Get-FitFont $g $Weekday 22 ($W * 0.95)
$weekdayBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 190, 194, 200))
$weekdayBand = New-Object System.Drawing.RectangleF 0, ($H * 0.66), $W, ($H * 0.16)
$g.DrawString($Weekday, $weekdayFont, $weekdayBrush, $weekdayBand, $fmt)

$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $timeFont.Dispose(); $dateFont.Dispose(); $weekdayFont.Dispose()
$timeBrush.Dispose(); $dateBrush.Dispose(); $weekdayBrush.Dispose(); $fmt.Dispose(); $fmtLeft.Dispose()
