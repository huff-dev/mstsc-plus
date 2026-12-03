# Rebuilds assets/ from the local Windows installation.
#
#   app.ico        - icon group 101 of mstsc.exe (all embedded sizes)
#   header.bmp     - title banner, cropped from reference.png
#   showoptions.bmp- "Show Options" glyph, cropped from reference.png
#
# reference.png must be a 421x260 screenshot of the real dialog (window frame
# included), exactly like the one committed here.

$ErrorActionPreference = 'Stop'
$root = $PSScriptRoot
$assets = Join-Path $root 'assets'
New-Item -ItemType Directory -Force -Path $assets | Out-Null

$src = @'
using System;
using System.IO;
using System.Runtime.InteropServices;
public class IcoExport {
  [DllImport("kernel32.dll", SetLastError=true, CharSet=CharSet.Unicode)]
  public static extern IntPtr LoadLibraryExW(string f, IntPtr h, uint flags);
  [DllImport("kernel32.dll")] public static extern IntPtr FindResourceW(IntPtr h, IntPtr name, IntPtr type);
  [DllImport("kernel32.dll")] public static extern IntPtr LoadResource(IntPtr h, IntPtr res);
  [DllImport("kernel32.dll")] public static extern IntPtr LockResource(IntPtr data);
  [DllImport("kernel32.dll")] public static extern uint SizeofResource(IntPtr h, IntPtr res);

  public static void Save(string exe, int group, string outfile) {
    IntPtr h = LoadLibraryExW(exe, IntPtr.Zero, 0x2);
    IntPtr gr = FindResourceW(h, (IntPtr)group, (IntPtr)14);
    byte[] g = new byte[SizeofResource(h, gr)];
    Marshal.Copy(LockResource(LoadResource(h, gr)), g, 0, g.Length);
    int count = BitConverter.ToUInt16(g, 4);
    var imgs = new byte[count][];
    for (int i = 0; i < count; i++) {
      int id = BitConverter.ToUInt16(g, 6 + i * 14 + 12);
      IntPtr ir = FindResourceW(h, (IntPtr)id, (IntPtr)3);
      imgs[i] = new byte[SizeofResource(h, ir)];
      Marshal.Copy(LockResource(LoadResource(h, ir)), imgs[i], 0, imgs[i].Length);
    }
    using (var ms = new MemoryStream())
    using (var bw = new BinaryWriter(ms)) {
      bw.Write((ushort)0); bw.Write((ushort)1); bw.Write((ushort)count);
      int off = 6 + 16 * count;                       // ICONDIRENTRY is 16 bytes
      for (int i = 0; i < count; i++) {
        int o = 6 + i * 14;                           // GRPICONDIRENTRY is 14
        bw.Write(g[o]); bw.Write(g[o + 1]); bw.Write(g[o + 2]); bw.Write(g[o + 3]);
        bw.Write(BitConverter.ToUInt16(g, o + 4));
        bw.Write(BitConverter.ToUInt16(g, o + 6));
        bw.Write((uint)imgs[i].Length);
        bw.Write((uint)off);
        off += imgs[i].Length;
      }
      foreach (var img in imgs) bw.Write(img);
      bw.Flush();
      File.WriteAllBytes(outfile, ms.ToArray());
    }
  }
}
'@
Add-Type $src

$mstsc = Join-Path $env:SystemRoot 'System32\mstsc.exe'
[IcoExport]::Save($mstsc, 101, (Join-Path $assets 'app.ico'))
"wrote assets\app.ico"

$reference = Join-Path $root 'reference.png'
if (Test-Path -LiteralPath $reference) {
    Add-Type -AssemblyName System.Drawing
    $shot = [System.Drawing.Bitmap]::FromFile($reference)
    if ($shot.Width -ne 421 -or $shot.Height -ne 260) {
        throw "reference.png must be the 421x260 window capture"
    }
    $fmt = [System.Drawing.Imaging.ImageFormat]::Bmp
    $pixel = [System.Drawing.Imaging.PixelFormat]::Format24bppRgb

    # client origin in the window capture is (8, 31)
    $banner = $shot.Clone((New-Object System.Drawing.Rectangle 8, 31, 405, 72), $pixel)
    $banner.Save((Join-Path $assets 'header.bmp'), $fmt)
    $banner.Dispose()

    $glyph = $shot.Clone((New-Object System.Drawing.Rectangle 18, 219, 24, 24), $pixel)
    $glyph.Save((Join-Path $assets 'showoptions.bmp'), $fmt)
    $glyph.Dispose()

    $shot.Dispose()
    "wrote assets\header.bmp, assets\showoptions.bmp"
} else {
    "reference.png not found - kept existing banner/glyph bitmaps"
}
