// Read-only window-icon reader for tests/uia_probe.ps1 (native_smoke's a11y
// scenario). It reads the class icon of one window and icon resource 1 of one
// executable, and compares their colour and mask pixels. Every handle it
// creates is released; the class icon belongs to the window and is never
// destroyed. It sends no message and no input to the window.
using System;
using System.Runtime.InteropServices;

public sealed class VfaIconReading {
    public bool ClassIcon;
    public bool SmallClassIcon;
    public int Width;
    public int Height;
    public bool MatchesApplicationIcon;
}

public static class VfaIconReader {
    const int GCLP_HICON = -14;
    const int GCLP_HICONSM = -34;
    const uint IMAGE_ICON = 1;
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

    public static VfaIconReading Read(IntPtr window, string executable) {
        VfaIconReading reading = new VfaIconReading();
        IntPtr classIcon = GetClassLongPtrW(window, GCLP_HICON);
        reading.SmallClassIcon = GetClassLongPtrW(window, GCLP_HICONSM) != IntPtr.Zero;
        if (classIcon == IntPtr.Zero) {
            return reading;
        }
        reading.ClassIcon = true;
        int width, height;
        byte[] shown = Image(classIcon, out width, out height);
        reading.Width = width;
        reading.Height = height;
        IntPtr module = LoadLibraryExW(executable, IntPtr.Zero,
            LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE);
        if (module == IntPtr.Zero) {
            throw new InvalidOperationException("cannot map the application executable");
        }
        try {
            // The same size the window's icon has, so both come from the
            // same icon image of the group.
            IntPtr loaded = LoadImageW(module, new IntPtr(1), IMAGE_ICON, width, height, 0);
            if (loaded == IntPtr.Zero) {
                throw new InvalidOperationException("the application executable has no icon resource 1");
            }
            try {
                int loadedWidth, loadedHeight;
                byte[] expected = Image(loaded, out loadedWidth, out loadedHeight);
                bool same = loadedWidth == width && loadedHeight == height
                    && expected.Length == shown.Length;
                for (int i = 0; same && i < shown.Length; i++) {
                    same = shown[i] == expected[i];
                }
                reading.MatchesApplicationIcon = same;
            } finally {
                DestroyIcon(loaded);
            }
        } finally {
            FreeLibrary(module);
        }
        return reading;
    }
}
