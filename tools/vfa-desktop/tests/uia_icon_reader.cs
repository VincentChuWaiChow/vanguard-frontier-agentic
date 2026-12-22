// Read-only window-icon reader for tests/uia_probe.ps1 (native_smoke's a11y
// and app_launch scenarios). It reads the large and the small class icon of one
// window and icon resource 1 of one executable at each of the two sizes, and
// compares their colour and mask pixels. Every handle it creates is released;
// the class icons belong to the window class and are never destroyed. It
// sends no message and no input to the window.
//
// For app_launch it also compares every image of that icon resource with an
// .ico file, and finds the top-level windows of one process ID (at the end).
using System;
using System.Collections.Generic;
using System.IO;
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

// Every image of an executable's icon resource 1 against an .ico file.
public sealed class VfaIconImages {
    // The sizes each directory lists, in its order.
    public int[] StoredSizes;
    public int[] ReferenceSizes;
    // For each stored size, the pixels whose colour or mask differs; -1 when
    // the two images do not both have exactly that size.
    public int[] DifferentPixels;
}

public static class VfaIconReader {
    const int GCLP_HICON = -14;
    const int GCLP_HICONSM = -34;
    const uint IMAGE_ICON = 1;
    // The image sizes of brand/vfa.ico (tests/brand_icon.rs checks them).
    static readonly int[] SourceSizes = { 16, 20, 24, 32, 40, 48, 64, 128, 256 };
    const uint LOAD_LIBRARY_AS_DATAFILE = 0x2;
    const uint LOAD_LIBRARY_AS_IMAGE_RESOURCE = 0x20;
    const uint LR_LOADFROMFILE = 0x10;
    const int RT_GROUP_ICON = 14;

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
    [DllImport("user32.dll", CharSet = CharSet.Unicode, EntryPoint = "LoadImageW")] static extern IntPtr LoadImageFile(IntPtr module, string path, uint type, int cx, int cy, uint flags);
    [DllImport("user32.dll")] static extern IntPtr CopyImage(IntPtr image, uint type, int cx, int cy, uint flags);
    [DllImport("user32.dll")] static extern bool DestroyIcon(IntPtr icon);
    [DllImport("gdi32.dll")] static extern IntPtr CreateCompatibleDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern bool DeleteDC(IntPtr dc);
    [DllImport("gdi32.dll")] static extern int GetObjectW(IntPtr handle, int size, out BITMAP bitmap);
    [DllImport("gdi32.dll")] static extern int GetDIBits(IntPtr dc, IntPtr bitmap, uint start, uint lines, byte[] bits, ref BITMAPINFOHEADER info, uint usage);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr handle);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr LoadLibraryExW(string path, IntPtr file, uint flags);
    [DllImport("kernel32.dll")] static extern bool FreeLibrary(IntPtr module);
    [DllImport("kernel32.dll")] static extern IntPtr FindResourceW(IntPtr module, IntPtr name, IntPtr type);
    [DllImport("kernel32.dll")] static extern IntPtr LoadResource(IntPtr module, IntPtr resource);
    [DllImport("kernel32.dll")] static extern IntPtr LockResource(IntPtr data);
    [DllImport("kernel32.dll")] static extern uint SizeofResource(IntPtr module, IntPtr resource);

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

    // Mapped as data: none of the executable's code runs.
    static IntPtr MapAsData(string executable) {
        IntPtr module = LoadLibraryExW(executable, IntPtr.Zero,
            LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE);
        if (module == IntPtr.Zero) {
            throw new InvalidOperationException("cannot map the application executable");
        }
        return module;
    }

    // The sizes an icon directory lists. A file's entries are 16 bytes long, a
    // group resource's 14; both start with the width, where 0 means 256.
    static int[] Sizes(byte[] directory, int entry) {
        if (directory.Length < 6 || BitConverter.ToUInt16(directory, 0) != 0
            || BitConverter.ToUInt16(directory, 2) != 1) {
            throw new InvalidOperationException("not an icon directory");
        }
        int[] sizes = new int[BitConverter.ToUInt16(directory, 4)];
        if (directory.Length < 6 + sizes.Length * entry) {
            throw new InvalidOperationException("the icon directory is truncated");
        }
        for (int i = 0; i < sizes.Length; i++) {
            int width = directory[6 + i * entry];
            sizes[i] = width == 0 ? 256 : width;
        }
        return sizes;
    }

    static byte[] GroupDirectory(IntPtr module) {
        IntPtr found = FindResourceW(module, new IntPtr(1), new IntPtr(RT_GROUP_ICON));
        IntPtr data = found == IntPtr.Zero ? IntPtr.Zero : LockResource(LoadResource(module, found));
        if (data == IntPtr.Zero) {
            throw new InvalidOperationException("the application executable has no icon resource 1");
        }
        byte[] bytes = new byte[SizeofResource(module, found)];
        Marshal.Copy(data, bytes, 0, bytes.Length);
        return bytes;
    }

    // Every image the resource lists, loaded at its own size by Windows from
    // the mapped executable and from the file, and compared here in memory.
    public static VfaIconImages CompareImages(string executable, string reference) {
        VfaIconImages images = new VfaIconImages();
        images.ReferenceSizes = Sizes(File.ReadAllBytes(reference), 16);
        IntPtr module = MapAsData(executable);
        try {
            images.StoredSizes = Sizes(GroupDirectory(module), 14);
            images.DifferentPixels = new int[images.StoredSizes.Length];
            for (int i = 0; i < images.StoredSizes.Length; i++) {
                int size = images.StoredSizes[i];
                IntPtr wanted = LoadImageFile(IntPtr.Zero, reference, IMAGE_ICON, size, size,
                    LR_LOADFROMFILE);
                if (wanted == IntPtr.Zero) {
                    throw new InvalidOperationException("cannot load a reference icon image");
                }
                try {
                    int width, height;
                    byte[] shown = Image(wanted, out width, out height);
                    images.DifferentPixels[i] = width == size && height == size
                        ? DifferentPixels(module, shown, width, height, 0) : -1;
                } finally {
                    DestroyIcon(wanted);
                }
            }
        } finally {
            FreeLibrary(module);
        }
        return images;
    }

    public static VfaIconReading Read(IntPtr window, string executable) {
        VfaIconReading reading = new VfaIconReading();
        IntPtr classIcon = GetClassLongPtrW(window, GCLP_HICON);
        IntPtr smallIcon = GetClassLongPtrW(window, GCLP_HICONSM);
        reading.ClassIcon = classIcon != IntPtr.Zero;
        reading.SmallClassIcon = smallIcon != IntPtr.Zero;
        IntPtr module = MapAsData(executable);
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

// The top-level windows of one process ID. Of every other window only the
// owning process ID is asked for; nothing is sent to any window.
public static class VfaWindowFinder {
    delegate bool EnumWindowsProc(IntPtr window, IntPtr parameter);
    [DllImport("user32.dll", SetLastError = true)] static extern bool EnumWindows(EnumWindowsProc callback, IntPtr parameter);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();

    // Whether the window being read is the foreground window. Only this
    // equality leaves the function: the foreground handle is not reported,
    // nothing is asked of it, and the foreground is not changed. The caller
    // reports the answer only if the window then passes validation.
    public static bool IsForeground(long window) {
        return GetForegroundWindow() == new IntPtr(window);
    }

    // Hidden ones, such as an input method's helper windows, only on request.
    public static long[] Find(int process, bool hiddenToo) {
        List<long> found = new List<long>();
        bool complete = EnumWindows(delegate(IntPtr window, IntPtr parameter) {
            uint owner;
            GetWindowThreadProcessId(window, out owner);
            if (owner == (uint)process && (hiddenToo || IsWindowVisible(window))) {
                found.Add(window.ToInt64());
            }
            return true;
        }, IntPtr.Zero);
        if (!complete) { throw new InvalidOperationException("cannot list the top-level windows"); }
        return found.ToArray();
    }
}
