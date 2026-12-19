param(
  [Parameter(Mandatory=$true)][string]$Time,
  [string]$AmPm = '',
  [Parameter(Mandatory=$true)][string]$Date,
  [Parameter(Mandatory=$true)][string]$Weekday,
  [Parameter(Mandatory=$true)][string]$BasePath,
  [Parameter(Mandatory=$true)][string]$OutPath,
  [int]$Rtl = 0   # 1 = date and weekday are right-to-left text (Hebrew)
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

# Centered layout for the lines; a right-aligned variant for the AM/PM
# badge (both vertically centered).
$fmt = New-Object System.Drawing.StringFormat
$fmt.Alignment = [System.Drawing.StringAlignment]::Center
$fmt.LineAlignment = [System.Drawing.StringAlignment]::Center
$fmtRight = New-Object System.Drawing.StringFormat
$fmtRight.Alignment = [System.Drawing.StringAlignment]::Far
$fmtRight.LineAlignment = [System.Drawing.StringAlignment]::Center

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

# --- Line 1: time, the star of the key. Fitted alone so 12h and 24h get
# the same big size (AM/PM is a separate small badge, top-right corner). ---
$timeSize = 60
$timeFont = $null
while ($true) {
  if ($timeFont) { $timeFont.Dispose() }
  $timeFont = New-Object System.Drawing.Font("Segoe UI", $timeSize, [System.Drawing.FontStyle]::Bold)
  if ($g.MeasureString($Time, $timeFont).Width -le ($W * 0.94) -or $timeSize -le 18) { break }
  $timeSize -= 2
}

$timeBand = New-Object System.Drawing.RectangleF 0, ($H * 0.20), $W, ($H * 0.32)
$timeBrush = [System.Drawing.Brushes]::White
$g.DrawString($Time, $timeFont, $timeBrush, $timeBand, $fmt)

# AM/PM badge (12h only): small white text, top-right corner, clearly
# separated from the time so it can never crowd it.
if ($AmPm) {
  $ampmFont = New-Object System.Drawing.Font("Segoe UI", [int]($timeSize * 0.42), [System.Drawing.FontStyle]::Bold)
  $ampmBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 220, 220, 220))
  $ampmBand = New-Object System.Drawing.RectangleF ($W * 0.58), ($H * 0.04), ($W * 0.40), ($H * 0.16)
  $g.DrawString($AmPm, $ampmFont, $ampmBrush, $ampmBand, $fmtRight)
  $ampmFont.Dispose(); $ampmBrush.Dispose()
}

# Date and weekday only (the time is already drawn): in RTL the day number
# must sit to the right of the month.
if ($Rtl -eq 1) { $fmt.FormatFlags = $fmt.FormatFlags -bor [System.Drawing.StringFormatFlags]::DirectionRightToLeft }

# --- Line 2: date, e.g. "Aug 6" (clearly secondary to the time) ---
$dateFont = Get-FitFont $g $Date 26 ($W * 0.92)
$dateBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 235, 235, 235))
$dateBand = New-Object System.Drawing.RectangleF 0, ($H * 0.50), $W, ($H * 0.16)
$g.DrawString($Date, $dateFont, $dateBrush, $dateBand, $fmt)

# --- Line 3: full weekday name, e.g. "Thursday" (slightly dimmer, still white) ---
$weekdayFont = Get-FitFont $g $Weekday 22 ($W * 0.95)
$weekdayBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 215, 215, 215))
$weekdayBand = New-Object System.Drawing.RectangleF 0, ($H * 0.66), $W, ($H * 0.16)
$g.DrawString($Weekday, $weekdayFont, $weekdayBrush, $weekdayBand, $fmt)

$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $timeFont.Dispose(); $dateFont.Dispose(); $weekdayFont.Dispose()
$timeBrush.Dispose(); $dateBrush.Dispose(); $weekdayBrush.Dispose(); $fmt.Dispose(); $fmtRight.Dispose()
