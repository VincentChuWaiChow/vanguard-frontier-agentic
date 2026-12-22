// Read-only window-icon reader for tests/uia_probe.ps1 (native_smoke's a11y
// scenario). It reads the large and the small class icon of one window and icon
// resource 1 of one executable at each of the two sizes, and compares their
// colour and mask pixels. Every handle it creates is released; the class icons
// belong to the window class and are never destroyed. It
// sends no message and no input to the window.
using System;
using System.Runtime.InteropServices;

public sealed class VfaIconReading {
    public bool ClassIcon;
    public bool SmallClassIcon;
    public int Width;
    public int Height;
    public bool MatchesApplicationIcon;
    public int SmallWidth;
    public int SmallHeight;
    // Pixels whose colour or mask differs from the application's image of the
    // same size; -1 until both images were read at one size.
    public int SmallDifferentPixels = -1;
    public bool SmallMatchesApplicationIcon;
    // Observation only: for each size in SourceSizes, the pixels that differ
    // when Windows itself (CopyImage) scales the application's image of that
    // size to the small icon's size.
    public int[] SmallSourceSizes = new int[0];
    public int[] SmallSourceDifferentPixels = new int[0];
    // The first of those sizes with no differing pixel; 0 when there is none.
    public int SmallScaledFromSize;
}

public static class VfaIconReader {
    const int GCLP_HICON = -14;
    const int GCLP_HICONSM = -34;
    const uint IMAGE_ICON = 1;
    // The image sizes of brand/vfa.ico (tests/brand_icon.rs checks them).
    static readonly int[] SourceSizes = { 16, 20, 24, 32, 40, 48, 64, 128, 256 };
    const uint LOAD_LIBRARY_AS_DATAFILE = 0x2;
    const uint LOAD_LIBRARY_AS_IMAGE_RESOURCE = 0x20;

    [StructLayout(LayoutKind.Sequential)]
    struct ICONINFO {
        public bool fIcon;
        public int xHotspot;
        public int yHotspot;
        public IntPtr hbmMask;
        public IntPtr hbmColor;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct BITMAP {
        public int bmType;
        public int bmWidth;
        public int bmHeight;
        public int bmWidthBytes;
        public ushort bmPlanes;
        public ushort bmBitsPixel;
        public IntPtr bmBits;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct BITMAPINFOHEADER {
        public uint biSize;
        public int biWidth;
        public int biHeight;
        public ushort biPlanes;
        public ushort biBitCount;
        public uint biCompression;
        public uint biSizeImage;
        public int biXPelsPerMeter;
        public int biYPelsPerMeter;
        public uint biClrUsed;
        public uint biClrImportant;
    }

    [DllImport("user32.dll")] static extern IntPtr GetClassLongPtrW(IntPtr window, int index);
    [DllImport("user32.dll")] static extern bool GetIconInfo(IntPtr icon, out ICONINFO info);
    [DllImport("user32.dll")] static extern IntPtr LoadImageW(IntPtr module, IntPtr name, uint type, int cx, int cy, uint flags);
    [DllImport("user32.dll")] static extern IntPtr CopyImage(IntPtr image, uint type, int cx, int cy, uint flags);
    [DllImport("user32.dll")] static extern bool DestroyIcon(IntPtr icon);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern int GetObjectW(IntPtr handle, int size, out BITMAP bitmap);
    [DllImport("gdi32.dll")] static extern int GetDIBits(IntPtr dc, IntPtr bitmap, uint start, uint lines, byte[] bits, ref BITMAPINFOHEADER info, uint usage);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr handle);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr LoadLibraryExW(string path, IntPtr file, uint flags);
    [DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr module);

    static byte[] Pixels(IntPtr dc, IntPtr bitmap, out int width, out int height) {
        BITMAP header;
        if (GetObjectW(bitmap, Marshal.SizeOf(typeof(BITMAP)), out header) == 0) {
            throw new InvalidOperationException("cannot read an icon bitmap");
        }
        width = header.bmWidth;
        height = header.bmHeight;
        BITMAPINFOHEADER info = new BITMAPINFOHEADER();
        info.biSize = (uint)Marshal.SizeOf(typeof(BITMAPINFOHEADER));
        info.biWidth = width;
        info.biHeight = -height;
        info.biPlanes = 1;
        info.biBitCount = 32;
        byte[] bits = new byte[width * height * 4];
        if (GetDIBits(dc, bitmap, 0, (uint)height, bits, ref info, 0) != height) {
            throw new InvalidOperationException("cannot copy an icon bitmap");
        }
        return bits;
    }

    // Colour and mask pixels of a colour icon, as one array.
    static byte[] Image(IntPtr icon, out int width, out int height) {
        ICONINFO info;
        if (!GetIconInfo(icon, out info)) {
            throw new InvalidOperationException("cannot read the icon");
        }
        IntPtr dc = CreateCompatibleDC(IntPtr.Zero);
        try {
            if (info.hbmColor == IntPtr.Zero) {
                throw new InvalidOperationException("the icon has no colour bitmap");
            }
            int maskWidth, maskHeight;
            byte[] color = Pixels(dc, info.hbmColor, out width, out height);
            byte[] mask = Pixels(dc, info.hbmMask, out maskWidth, out maskHeight);
            if (maskWidth != width || maskHeight != height) {
                throw new InvalidOperationException("the icon mask has another size");
            }
            byte[] all = new byte[color.Length + mask.Length];
            Buffer.BlockCopy(color, 0, all, 0, color.Length);
            Buffer.BlockCopy(mask, 0, all, color.Length, mask.Length);
            return all;
        } finally {
            DeleteDC(dc);
            if (info.hbmColor != IntPtr.Zero) { DeleteObject(info.hbmColor); }
            if (info.hbmMask != IntPtr.Zero) { DeleteObject(info.hbmMask); }
        }
    }

    // Pixels whose colour or mask differs between two readings of Image() at
    // one size; -1 when the readings have different sizes.
    static int Difference(byte[] shown, int width, int height, IntPtr icon) {
        int otherWidth, otherHeight;
        byte[] other = Image(icon, out otherWidth, out otherHeight);
        if (otherWidth != width || otherHeight != height || other.Length != shown.Length) {
            return -1;
        }
        // Image() returns the colour plane, then the mask plane.
        int plane = shown.Length / 2;
        int different = 0;
        for (int at = 0; at < plane; at += 4) {
            bool same = true;
            for (int c = 0; c < 4; c++) {
                same = same && shown[at + c] == other[at + c]
                    && shown[plane + at + c] == other[plane + at + c];
            }
            if (!same) { different++; }
        }
        return different;
    }

    // `shown` against icon resource 1 of `module`. With `source` 0 the
    // resource is loaded at the shown icon's own size, so both come from the
    // same icon image of the group. Otherwise it is loaded at `source` pixels
    // and Windows scales that copy to the shown icon's size.
    static int DifferentPixels(IntPtr module, byte[] shown, int width, int height, int source) {
        bool scale = source != 0;
        IntPtr loaded = LoadImageW(module, new IntPtr(1), IMAGE_ICON,
            scale ? source : width, scale ? source : height, 0);
        if (loaded == IntPtr.Zero) {
            throw new InvalidOperationException("the application executable has no icon resource 1");
        }
        try {
            if (!scale) { return Difference(shown, width, height, loaded); }
            IntPtr scaled = CopyImage(loaded, IMAGE_ICON, width, height, 0);
            if (scaled == IntPtr.Zero) {
                throw new InvalidOperationException("cannot scale an icon image");
            }
            try {
                return Difference(shown, width, height, scaled);
            } finally {
                DestroyIcon(scaled);
            }
        } finally {
            DestroyIcon(loaded);
        }
    }

    public static VfaIconReading Read(IntPtr window, string executable) {
        VfaIconReading reading = new VfaIconReading();
        IntPtr classIcon = GetClassLongPtrW(window, GCLP_HICON);
        IntPtr smallIcon = GetClassLongPtrW(window, GCLP_HICONSM);
        reading.ClassIcon = classIcon != IntPtr.Zero;
        reading.SmallClassIcon = smallIcon != IntPtr.Zero;
        IntPtr module = LoadLibraryExW(executable, IntPtr.Zero,
            LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE);
        if (module == IntPtr.Zero) {
            throw new InvalidOperationException("cannot map the application executable");
        }
        try {
            int width, height;
            if (reading.ClassIcon) {
                byte[] shown = Image(classIcon, out width, out height);
                reading.Width = width;
                reading.Height = height;
                reading.MatchesApplicationIcon =
                    DifferentPixels(module, shown, width, height, 0) == 0;
            }
            if (reading.SmallClassIcon) {
                byte[] shown = Image(smallIcon, out width, out height);
                reading.SmallWidth = width;
                reading.SmallHeight = height;
                reading.SmallDifferentPixels = DifferentPixels(module, shown, width, height, 0);
                reading.SmallMatchesApplicationIcon = reading.SmallDifferentPixels == 0;
                reading.SmallSourceSizes = SourceSizes;
                reading.SmallSourceDifferentPixels = new int[SourceSizes.Length];
                for (int i = 0; i < SourceSizes.Length; i++) {
                    reading.SmallSourceDifferentPixels[i] =
                        DifferentPixels(module, shown, width, height, SourceSizes[i]);
                    if (reading.SmallScaledFromSize == 0
                        && reading.SmallSourceDifferentPixels[i] == 0) {
                        reading.SmallScaledFromSize = SourceSizes[i];
                    }
                }
            }
        } finally {
            FreeLibrary(module);
        }
        return reading;
    }
}
