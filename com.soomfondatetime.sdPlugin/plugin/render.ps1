param(
  [Parameter(Mandatory=$true)][string]$Time,
  [string]$AmPm = '',
  [Parameter(Mandatory=$true)][string]$Date,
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

# --- Time: big, centered in the upper half. Auto-shrink until time + AM/PM fit. ---
# Note: font sizes are in points (64pt ~= 85px at 96dpi) while bands and
# MeasureString results are pixels; the fit loop normalizes the mismatch by
# measuring actual pixel width, so this stays correct as long as the fit
# budget (0.92 * W) is respected.
$timeSize = 64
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
  if (($timeW + $ampmW) -le ($W * 0.92) -or $timeSize -le 20) { break }
  $timeSize -= 2
}

$timeBand = New-Object System.Drawing.RectangleF 0, ($H * 0.16), $W, ($H * 0.44)
$g.DrawString($Time, $timeFont, [System.Drawing.Brushes]::White, $timeBand, $fmt)

# AM/PM sits as a small dim badge right of the time (12h format only).
# The time + gap + AM/PM are centered as one composite so nothing clips at
# the right edge (the fit loop above already sized the font for it).
if ($AmPm) {
  $timeW = $g.MeasureString($Time, $timeFont).Width
  $ampmFont = New-Object System.Drawing.Font("Segoe UI", [int]($timeSize * 0.42), [System.Drawing.FontStyle]::Bold)
  $ampmW = $g.MeasureString($AmPm, $ampmFont).Width
  $ampmBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 205, 210, 220))
  $gap = 4
  $compositeW = $timeW + $gap + $ampmW
  $leftX = ($W - $compositeW) / 2
  $timeLeftBand = New-Object System.Drawing.RectangleF $leftX, ($H * 0.16), $timeW, ($H * 0.44)
  $g.DrawString($Time, $timeFont, [System.Drawing.Brushes]::White, $timeLeftBand, $fmtLeft)
  $ampmBand = New-Object System.Drawing.RectangleF ($leftX + $timeW + $gap), ($H * 0.16), ($ampmW + 2), ($H * 0.44)
  $g.DrawString($AmPm, $ampmFont, $ampmBrush, $ampmBand, $fmtLeft)
  $ampmFont.Dispose(); $ampmBrush.Dispose()
}

# --- Date: small dim line under the time. ---
$dateFont = New-Object System.Drawing.Font("Segoe UI", 15, [System.Drawing.FontStyle]::Regular)
$dateBrush = New-Object System.Drawing.SolidBrush ([System.Drawing.Color]::FromArgb(255, 170, 178, 190))
$dateBand = New-Object System.Drawing.RectangleF 0, ($H * 0.68), $W, ($H * 0.20)
$g.DrawString($Date, $dateFont, $dateBrush, $dateBand, $fmt)

$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose(); $timeFont.Dispose(); $dateFont.Dispose(); $fmt.Dispose(); $fmtLeft.Dispose()
