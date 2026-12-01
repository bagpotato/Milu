param(
    [switch]$CleanTarget
)

$ErrorActionPreference = "Stop"

$RootDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$ProductVersion = "0.2.0"
$MsiName = "Milu-$ProductVersion-x64.msi"
$MsiOutPath = Join-Path $RootDir $MsiName

Push-Location $RootDir
try {
    Write-Host "[1/4] Building release binary..." -ForegroundColor Cyan
    $prevEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    & cargo build --release --offline 2>&1 | Out-Host
    $cargoExit = $LASTEXITCODE
    if ($cargoExit -ne 0) {
        & cargo build --release 2>&1 | Out-Host
        $cargoExit = $LASTEXITCODE
    }
    $ErrorActionPreference = $prevEap
    if ($cargoExit -ne 0) {
        throw "cargo build --release failed with exit code $cargoExit"
    }

    $ExePath = Join-Path $RootDir "target\release\milu.exe"
    if (-not (Test-Path $ExePath)) {
        throw "Expected binary not found at $ExePath"
    }

    Write-Host "[2/4] Running self-check on milu.exe..." -ForegroundColor Cyan
    & $ExePath --check
    if ($LASTEXITCODE -ne 0) {
        throw "milu.exe --check failed with exit code $LASTEXITCODE"
    }

    $WorkDir = Join-Path ([System.IO.Path]::GetTempPath()) ("milu_msi_" + [Guid]::NewGuid().ToString("N"))
    New-Item -ItemType Directory -Path $WorkDir -Force | Out-Null

    try {
        $IcoPath = Join-Path $WorkDir "milu.ico"
        $CabPath = Join-Path $WorkDir "milu.cab"
        $DdfPath = Join-Path $WorkDir "milu.ddf"

        Write-Host "[3/4] Generating icon and compressed cabinet (makecab.exe)..." -ForegroundColor Cyan

        $DdfContent = @"
.OPTION EXPLICIT
.Set CabinetNameTemplate=milu.cab
.Set DiskDirectoryTemplate=$WorkDir
.Set InfFileName=$WorkDir\setup.inf
.Set RptFileName=$WorkDir\setup.rpt
.Set CompressionType=MSZIP
.Set Cabinet=ON
.Set Compress=ON
.Set MaxDiskSize=0
"$ExePath" milu.exe
"@
        [System.IO.File]::WriteAllText($DdfPath, $DdfContent, [System.Text.Encoding]::ASCII)

        $prevEap = $ErrorActionPreference
        $ErrorActionPreference = "Continue"
        $makecabOut = & makecab.exe /V0 /F $DdfPath 2>&1
        $cabExit = $LASTEXITCODE
        $ErrorActionPreference = $prevEap
        if ($cabExit -ne 0 -or -not (Test-Path $CabPath)) {
            throw "makecab.exe failed: $makecabOut"
        }

        Write-Host "[4/4] Building $MsiName via Windows Installer API..." -ForegroundColor Cyan

        if (Test-Path $MsiOutPath) {
            Remove-Item -Force $MsiOutPath
        }

        $CSharpSource = @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;

public static class MiluMsiBuilder
{
    private static readonly IntPtr MSIDBOPEN_CREATEDIRECT = new IntPtr(4);
    private const uint VT_I2 = 2;
    private const uint VT_I4 = 3;
    private const uint VT_LPSTR = 30;

    private const uint PID_CODEPAGE = 1;
    private const uint PID_TITLE = 2;
    private const uint PID_SUBJECT = 3;
    private const uint PID_AUTHOR = 4;
    private const uint PID_KEYWORDS = 5;
    private const uint PID_COMMENTS = 6;
    private const uint PID_TEMPLATE = 7;
    private const uint PID_REVNUMBER = 9;
    private const uint PID_PAGECOUNT = 14;
    private const uint PID_WORDCOUNT = 15;
    private const uint PID_APPNAME = 18;
    private const uint PID_SECURITY = 19;

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiOpenDatabaseW(string szDatabasePath, IntPtr szPersist, out uint phDatabase);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiDatabaseOpenViewW(uint hDatabase, string szQuery, out uint phView);

    [DllImport("msi.dll")]
    private static extern uint MsiViewExecute(uint hView, uint hRecord);

    [DllImport("msi.dll")]
    private static extern uint MsiViewClose(uint hView);

    [DllImport("msi.dll")]
    private static extern uint MsiCreateRecord(uint cParams);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiRecordSetStringW(uint hRecord, uint iField, string szValue);

    [DllImport("msi.dll")]
    private static extern uint MsiRecordSetInteger(uint hRecord, uint iField, int iValue);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiRecordSetStreamW(uint hRecord, uint iField, string szFilePath);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiGetSummaryInformationW(uint hDatabase, string szDatabasePath, uint uiUpdateCount, out uint phSummaryInfo);

    [DllImport("msi.dll", CharSet = CharSet.Unicode)]
    private static extern uint MsiSummaryInfoSetPropertyW(uint hSummaryInfo, uint uiProperty, uint uiDataType, int iValue, IntPtr pftValue, string szValue);

    [DllImport("msi.dll")]
    private static extern uint MsiSummaryInfoPersist(uint hSummaryInfo);

    [DllImport("msi.dll")]
    private static extern uint MsiDatabaseCommit(uint hDatabase);

    [DllImport("msi.dll")]
    private static extern uint MsiCloseHandle(uint hAny);

    private static void Check(uint rc, string op)
    {
        if (rc != 0)
        {
            throw new InvalidOperationException(string.Format("{0} failed with Win32/MSI error {1}", op, rc));
        }
    }

    private static void ExecSql(uint hDb, string sql)
    {
        uint hView = 0;
        try
        {
            Check(MsiDatabaseOpenViewW(hDb, sql, out hView), "OpenView: " + sql);
            Check(MsiViewExecute(hView, 0), "Execute: " + sql);
        }
        finally
        {
            if (hView != 0)
            {
                MsiViewClose(hView);
                MsiCloseHandle(hView);
            }
        }
    }

    private static void InsertRow(uint hDb, string sql, params object[] values)
    {
        uint hView = 0;
        uint hRec = 0;
        try
        {
            Check(MsiDatabaseOpenViewW(hDb, sql, out hView), "OpenView: " + sql);
            hRec = MsiCreateRecord((uint)values.Length);
            if (hRec == 0)
            {
                throw new InvalidOperationException("MsiCreateRecord failed");
            }
            for (int i = 0; i < values.Length; i++)
            {
                uint field = (uint)(i + 1);
                object val = values[i];
                if (val == null)
                {
                    continue;
                }
                if (val is int)
                {
                    Check(MsiRecordSetInteger(hRec, field, (int)val), "SetInteger");
                }
                else
                {
                    Check(MsiRecordSetStringW(hRec, field, val.ToString()), "SetString");
                }
            }
            Check(MsiViewExecute(hView, hRec), "ExecuteInsert: " + sql);
        }
        finally
        {
            if (hRec != 0) MsiCloseHandle(hRec);
            if (hView != 0)
            {
                MsiViewClose(hView);
                MsiCloseHandle(hView);
            }
        }
    }

    private static void InsertStreamRow(uint hDb, string sql, string name, string filePath)
    {
        uint hView = 0;
        uint hRec = 0;
        try
        {
            Check(MsiDatabaseOpenViewW(hDb, sql, out hView), "OpenView: " + sql);
            hRec = MsiCreateRecord(2);
            if (hRec == 0)
            {
                throw new InvalidOperationException("MsiCreateRecord failed");
            }
            Check(MsiRecordSetStringW(hRec, 1, name), "SetString(stream name)");
            Check(MsiRecordSetStreamW(hRec, 2, filePath), "SetStream(" + filePath + ")");
            Check(MsiViewExecute(hView, hRec), "ExecuteStreamInsert: " + sql);
        }
        finally
        {
            if (hRec != 0) MsiCloseHandle(hRec);
            if (hView != 0)
            {
                MsiViewClose(hView);
                MsiCloseHandle(hView);
            }
        }
    }

    public static void WriteCatIcon(string icoPath)
    {
        string[] grid = new string[]
        {
            "................",
            "..OO........OO..",
            ".OFPO......OPFO.",
            ".OFFO......OFFO.",
            ".OFFOOOOOOOOFFO.",
            ".OFFFFFFFFFFFFO.",
            ".OFFFFFFFFFFFFO.",
            ".OFFEEFFFFEEFFO.",
            ".OFFEEFFFFEEFFO.",
            ".OFFFFFPFFFFFFO.",
            ".OFFFFFFFFFFFFO.",
            "..OFFFFPPFFFFO..",
            "..OFFFFFFFFFFO..",
            "...OOFFFFFFOO...",
            ".....OOOOOO.....",
            "................"
        };

        int[] sizes = new int[] { 16, 32, 48 };
        List<byte[]> images = new List<byte[]>();

        foreach (int size in sizes)
        {
            int scale = size / 16;
            int andStride = ((size + 31) / 32) * 4;
            int pixelBytes = size * size * 4;
            int andBytes = andStride * size;
            byte[] dib = new byte[40 + pixelBytes + andBytes];

            using (MemoryStream ms = new MemoryStream(dib, true))
            using (BinaryWriter bw = new BinaryWriter(ms))
            {
                bw.Write(40);
                bw.Write(size);
                bw.Write(size * 2);
                bw.Write((ushort)1);
                bw.Write((ushort)32);
                bw.Write(0);
                bw.Write(pixelBytes);
                bw.Write(0);
                bw.Write(0);
                bw.Write(0);
                bw.Write(0);

                for (int y = size - 1; y >= 0; y--)
                {
                    int gy = y / scale;
                    string row = grid[gy];
                    for (int x = 0; x < size; x++)
                    {
                        int gx = x / scale;
                        char ch = row[gx];
                        byte r = 0, g = 0, b = 0, a = 0;
                        if (ch == 'O') { r = 0x44; g = 0x48; b = 0x5A; a = 0xFF; }
                        else if (ch == 'F') { r = 0x16; g = 0x17; b = 0x1E; a = 0xFF; }
                        else if (ch == 'P') { r = 0xB3; g = 0x62; b = 0x76; a = 0xFF; }
                        else if (ch == 'E') { r = 0xFF; g = 0xDC; b = 0x4A; a = 0xFF; }
                        bw.Write(b);
                        bw.Write(g);
                        bw.Write(r);
                        bw.Write(a);
                    }
                }

                for (int y = size - 1; y >= 0; y--)
                {
                    int gy = y / scale;
                    string row = grid[gy];
                    byte[] maskRow = new byte[andStride];
                    for (int x = 0; x < size; x++)
                    {
                        if (row[x / scale] == '.')
                        {
                            maskRow[x / 8] |= (byte)(0x80 >> (x % 8));
                        }
                    }
                    bw.Write(maskRow);
                }
            }
            images.Add(dib);
        }

        using (FileStream fs = new FileStream(icoPath, FileMode.Create, FileAccess.Write))
        using (BinaryWriter bw = new BinaryWriter(fs))
        {
            bw.Write((ushort)0);
            bw.Write((ushort)1);
            bw.Write((ushort)sizes.Length);

            int offset = 6 + sizes.Length * 16;
            for (int i = 0; i < sizes.Length; i++)
            {
                byte dim = (byte)sizes[i];
                bw.Write(dim);
                bw.Write(dim);
                bw.Write((byte)0);
                bw.Write((byte)0);
                bw.Write((ushort)1);
                bw.Write((ushort)32);
                bw.Write(images[i].Length);
                bw.Write(offset);
                offset += images[i].Length;
            }
            foreach (byte[] dib in images)
            {
                bw.Write(dib);
            }
        }
    }

    public static void Build(string msiPath, string exePath, string cabPath, string icoPath, string productVersion)
    {
        int exeSize = (int)new FileInfo(exePath).Length;
        string packageCode = "{" + Guid.NewGuid().ToString().ToUpperInvariant() + "}";
        // El ProductCode cambia en cada versión para que el .msi actualice la anterior (major upgrade).
        string productCode = "{DA31398B-548B-45EB-9D83-C0AEC244A179}";
        string upgradeCode = "{3F91D2A4-6E8B-4C50-9A12-7D4E8B2C0001}";

        uint hDb = 0;
        try
        {
            Check(MsiOpenDatabaseW(msiPath, MSIDBOPEN_CREATEDIRECT, out hDb), "MsiOpenDatabaseW");

            // Create standard Windows Installer tables
            ExecSql(hDb, "CREATE TABLE `Property` (`Property` CHAR(72) NOT NULL, `Value` LONGCHAR NOT NULL LOCALIZABLE PRIMARY KEY `Property`)");
            ExecSql(hDb, "CREATE TABLE `Directory` (`Directory` CHAR(72) NOT NULL, `Directory_Parent` CHAR(72), `DefaultDir` CHAR(255) NOT NULL LOCALIZABLE PRIMARY KEY `Directory`)");
            ExecSql(hDb, "CREATE TABLE `Component` (`Component` CHAR(72) NOT NULL, `ComponentId` CHAR(38), `Directory_` CHAR(72) NOT NULL, `Attributes` SHORT NOT NULL, `Condition` CHAR(255), `KeyPath` CHAR(72) PRIMARY KEY `Component`)");
            ExecSql(hDb, "CREATE TABLE `Feature` (`Feature` CHAR(38) NOT NULL, `Feature_Parent` CHAR(38), `Title` CHAR(64) LOCALIZABLE, `Description` CHAR(255) LOCALIZABLE, `Display` SHORT, `Level` SHORT NOT NULL, `Directory_` CHAR(72), `Attributes` SHORT NOT NULL PRIMARY KEY `Feature`)");
            ExecSql(hDb, "CREATE TABLE `FeatureComponents` (`Feature_` CHAR(38) NOT NULL, `Component_` CHAR(72) NOT NULL PRIMARY KEY `Feature_`, `Component_`)");
            ExecSql(hDb, "CREATE TABLE `File` (`File` CHAR(72) NOT NULL, `Component_` CHAR(72) NOT NULL, `FileName` CHAR(255) NOT NULL LOCALIZABLE, `FileSize` LONG NOT NULL, `Version` CHAR(72), `Language` CHAR(20), `Attributes` SHORT, `Sequence` SHORT NOT NULL PRIMARY KEY `File`)");
            ExecSql(hDb, "CREATE TABLE `Media` (`DiskId` SHORT NOT NULL, `LastSequence` SHORT NOT NULL, `DiskPrompt` CHAR(64) LOCALIZABLE, `Cabinet` CHAR(255), `VolumeLabel` CHAR(32), `Source` CHAR(72) PRIMARY KEY `DiskId`)");
            ExecSql(hDb, "CREATE TABLE `Icon` (`Name` CHAR(72) NOT NULL, `Data` OBJECT NOT NULL PRIMARY KEY `Name`)");
            ExecSql(hDb, "CREATE TABLE `Shortcut` (`Shortcut` CHAR(72) NOT NULL, `Directory_` CHAR(72) NOT NULL, `Name` CHAR(128) NOT NULL LOCALIZABLE, `Component_` CHAR(72) NOT NULL, `Target` CHAR(72) NOT NULL, `Arguments` CHAR(255), `Description` CHAR(255) LOCALIZABLE, `Hotkey` SHORT, `Icon_` CHAR(72), `IconIndex` SHORT, `ShowCmd` SHORT, `WkDir` CHAR(72) PRIMARY KEY `Shortcut`)");
            ExecSql(hDb, "CREATE TABLE `Registry` (`Registry` CHAR(72) NOT NULL, `Root` SHORT NOT NULL, `Key` CHAR(255) NOT NULL LOCALIZABLE, `Name` CHAR(255) LOCALIZABLE, `Value` LONGCHAR LOCALIZABLE, `Component_` CHAR(72) NOT NULL PRIMARY KEY `Registry`)");
            ExecSql(hDb, "CREATE TABLE `RemoveFile` (`FileKey` CHAR(72) NOT NULL, `Component_` CHAR(72) NOT NULL, `FileName` CHAR(255) LOCALIZABLE, `DirProperty` CHAR(72) NOT NULL, `InstallMode` SHORT NOT NULL PRIMARY KEY `FileKey`)");
            ExecSql(hDb, "CREATE TABLE `Upgrade` (`UpgradeCode` CHAR(38) NOT NULL, `VersionMin` CHAR(20), `VersionMax` CHAR(20), `Language` CHAR(255), `Attributes` LONG NOT NULL, `Remove` CHAR(255), `ActionProperty` CHAR(72) NOT NULL PRIMARY KEY `UpgradeCode`, `VersionMin`, `VersionMax`, `Language`, `Attributes`)");
            ExecSql(hDb, "CREATE TABLE `CustomAction` (`Action` CHAR(72) NOT NULL, `Type` SHORT NOT NULL, `Source` CHAR(72), `Target` CHAR(255) PRIMARY KEY `Action`)");
            ExecSql(hDb, "CREATE TABLE `InstallExecuteSequence` (`Action` CHAR(72) NOT NULL, `Condition` CHAR(255), `Sequence` SHORT PRIMARY KEY `Action`)");
            ExecSql(hDb, "CREATE TABLE `AdminExecuteSequence` (`Action` CHAR(72) NOT NULL, `Condition` CHAR(255), `Sequence` SHORT PRIMARY KEY `Action`)");
            ExecSql(hDb, "CREATE TABLE `InstallUISequence` (`Action` CHAR(72) NOT NULL, `Condition` CHAR(255), `Sequence` SHORT PRIMARY KEY `Action`)");

            // Property table
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ProductCode", productCode);
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "UpgradeCode", upgradeCode);
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ProductName", "Milu");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ProductVersion", productVersion);
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "Manufacturer", "bagpotato");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ProductLanguage", "1033");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ALLUSERS", "2");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "MSIINSTALLPERUSER", "1");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "LIMITUI", "1");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ARPPRODUCTICON", "MiluIcon.ico");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "ARPNOMODIFY", "1");
            InsertRow(hDb, "INSERT INTO `Property` (`Property`, `Value`) VALUES (?, ?)", "SecureCustomProperties", "OLDPRODUCTS");

            // Directory table (per-user %LocalAppData%\Programs\Milu + Start Menu + Desktop)
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "TARGETDIR", null, "SourceDir");
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "LocalAppDataFolder", "TARGETDIR", ".");
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "MiluProgramsDir", "LocalAppDataFolder", "Programs");
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "INSTALLDIR", "MiluProgramsDir", "Milu");
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "ProgramMenuFolder", "TARGETDIR", ".");
            InsertRow(hDb, "INSERT INTO `Directory` (`Directory`, `Directory_Parent`, `DefaultDir`) VALUES (?, ?, ?)", "DesktopFolder", "TARGETDIR", ".");

            // Component table
            InsertRow(hDb, "INSERT INTO `Component` (`Component`, `ComponentId`, `Directory_`, `Attributes`, `Condition`, `KeyPath`) VALUES (?, ?, ?, ?, ?, ?)",
                "MainComponent", "{B4C21D10-5E7F-4A28-9B31-0D5E4C8A1001}", "INSTALLDIR", 256, null, "milu.exe");
            InsertRow(hDb, "INSERT INTO `Component` (`Component`, `ComponentId`, `Directory_`, `Attributes`, `Condition`, `KeyPath`) VALUES (?, ?, ?, ?, ?, ?)",
                "ShortcutsComponent", "{B4C21D10-5E7F-4A28-9B31-0D5E4C8A1002}", "INSTALLDIR", 4, null, "RegShortcutKey");

            // Feature & FeatureComponents
            InsertRow(hDb, "INSERT INTO `Feature` (`Feature`, `Feature_Parent`, `Title`, `Description`, `Display`, `Level`, `Directory_`, `Attributes`) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                "MainFeature", null, "Milu", "Windows Taskbar Virtual Cat Pet", 1, 1, "INSTALLDIR", 0);
            InsertRow(hDb, "INSERT INTO `FeatureComponents` (`Feature_`, `Component_`) VALUES (?, ?)", "MainFeature", "MainComponent");
            InsertRow(hDb, "INSERT INTO `FeatureComponents` (`Feature_`, `Component_`) VALUES (?, ?)", "MainFeature", "ShortcutsComponent");

            // File & Media & Embedded Cabinet Stream
            InsertRow(hDb, "INSERT INTO `File` (`File`, `Component_`, `FileName`, `FileSize`, `Version`, `Language`, `Attributes`, `Sequence`) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                "milu.exe", "MainComponent", "milu.exe", exeSize, null, null, 512, 1);
            InsertRow(hDb, "INSERT INTO `Media` (`DiskId`, `LastSequence`, `DiskPrompt`, `Cabinet`, `VolumeLabel`, `Source`) VALUES (?, ?, ?, ?, ?, ?)",
                1, 1, null, "#milu.cab", null, null);
            InsertStreamRow(hDb, "INSERT INTO `_Streams` (`Name`, `Data`) VALUES (?, ?)", "milu.cab", cabPath);

            // Icon stream
            InsertStreamRow(hDb, "INSERT INTO `Icon` (`Name`, `Data`) VALUES (?, ?)", "MiluIcon.ico", icoPath);

            // Shortcuts (Start Menu & Desktop)
            InsertRow(hDb, "INSERT INTO `Shortcut` (`Shortcut`, `Directory_`, `Name`, `Component_`, `Target`, `Arguments`, `Description`, `Hotkey`, `Icon_`, `IconIndex`, `ShowCmd`, `WkDir`) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                "StartMenuShortcut", "ProgramMenuFolder", "Milu", "ShortcutsComponent", "[#milu.exe]", null, "Windows Taskbar Virtual Cat Pet", null, "MiluIcon.ico", 0, 1, "INSTALLDIR");
            InsertRow(hDb, "INSERT INTO `Shortcut` (`Shortcut`, `Directory_`, `Name`, `Component_`, `Target`, `Arguments`, `Description`, `Hotkey`, `Icon_`, `IconIndex`, `ShowCmd`, `WkDir`) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
                "DesktopShortcut", "DesktopFolder", "Milu", "ShortcutsComponent", "[#milu.exe]", null, "Windows Taskbar Virtual Cat Pet", null, "MiluIcon.ico", 0, 1, "INSTALLDIR");

            // Registry keypath for ShortcutsComponent (HKCU)
            InsertRow(hDb, "INSERT INTO `Registry` (`Registry`, `Root`, `Key`, `Name`, `Value`, `Component_`) VALUES (?, ?, ?, ?, ?, ?)",
                "RegShortcutKey", 1, "Software\\Milu", "Installed", "#1", "ShortcutsComponent");

            // Clean up runtime config.json and folder on uninstall
            InsertRow(hDb, "INSERT INTO `RemoveFile` (`FileKey`, `Component_`, `FileName`, `DirProperty`, `InstallMode`) VALUES (?, ?, ?, ?, ?)",
                "RemoveRuntimeConfig", "MainComponent", "config.json", "INSTALLDIR", 2);
            InsertRow(hDb, "INSERT INTO `RemoveFile` (`FileKey`, `Component_`, `FileName`, `DirProperty`, `InstallMode`) VALUES (?, ?, ?, ?, ?)",
                "RemoveInstallDir", "MainComponent", null, "INSTALLDIR", 2);

            // Upgrade support
            InsertRow(hDb, "INSERT INTO `Upgrade` (`UpgradeCode`, `VersionMin`, `VersionMax`, `Language`, `Attributes`, `Remove`, `ActionProperty`) VALUES (?, ?, ?, ?, ?, ?, ?)",
                upgradeCode, "0.0.0", productVersion, null, 256, null, "OLDPRODUCTS");

            // CustomAction to auto-launch Milu after interactive install
            InsertRow(hDb, "INSERT INTO `CustomAction` (`Action`, `Type`, `Source`, `Target`) VALUES (?, ?, ?, ?)",
                "LaunchMilu", 226, "INSTALLDIR", "[#milu.exe]");

            // InstallExecuteSequence
            object[,] execSeq = new object[,]
            {
                { "FindRelatedProducts", null, 25 },
                { "AppSearch", null, 50 },
                { "ValidateProductID", null, 700 },
                { "CostInitialize", null, 800 },
                { "FileCost", null, 900 },
                { "CostFinalize", null, 1000 },
                { "InstallValidate", null, 1400 },
                { "InstallInitialize", null, 1500 },
                { "ProcessComponents", null, 1600 },
                { "UnpublishFeatures", null, 1800 },
                { "RemoveRegistryValues", null, 2600 },
                { "RemoveShortcuts", null, 3200 },
                { "RemoveFiles", null, 3500 },
                { "InstallFiles", null, 4000 },
                { "CreateShortcuts", null, 4500 },
                { "WriteRegistryValues", null, 5000 },
                { "RegisterUser", null, 6000 },
                { "RegisterProduct", null, 6100 },
                { "PublishFeatures", null, 6300 },
                { "PublishProduct", null, 6400 },
                { "InstallFinalize", null, 6600 },
                { "RemoveExistingProducts", "OLDPRODUCTS", 6700 },
                { "LaunchMilu", "NOT Installed AND NOT REMOVE AND UILevel >= 3", 6800 }
            };
            for (int i = 0; i < execSeq.GetLength(0); i++)
            {
                InsertRow(hDb, "INSERT INTO `InstallExecuteSequence` (`Action`, `Condition`, `Sequence`) VALUES (?, ?, ?)",
                    execSeq[i, 0], execSeq[i, 1], execSeq[i, 2]);
            }

            // AdminExecuteSequence
            object[,] adminSeq = new object[,]
            {
                { "CostInitialize", null, 800 },
                { "FileCost", null, 900 },
                { "CostFinalize", null, 1000 },
                { "InstallValidate", null, 1400 },
                { "InstallInitialize", null, 1500 },
                { "InstallFiles", null, 4000 },
                { "InstallFinalize", null, 6600 }
            };
            for (int i = 0; i < adminSeq.GetLength(0); i++)
            {
                InsertRow(hDb, "INSERT INTO `AdminExecuteSequence` (`Action`, `Condition`, `Sequence`) VALUES (?, ?, ?)",
                    adminSeq[i, 0], adminSeq[i, 1], adminSeq[i, 2]);
            }

            // InstallUISequence
            object[,] uiSeq = new object[,]
            {
                { "FindRelatedProducts", null, 25 },
                { "CostInitialize", null, 800 },
                { "FileCost", null, 900 },
                { "CostFinalize", null, 1000 },
                { "ExecuteAction", null, 1300 }
            };
            for (int i = 0; i < uiSeq.GetLength(0); i++)
            {
                InsertRow(hDb, "INSERT INTO `InstallUISequence` (`Action`, `Condition`, `Sequence`) VALUES (?, ?, ?)",
                    uiSeq[i, 0], uiSeq[i, 1], uiSeq[i, 2]);
            }

            // Summary Information Stream (Windows Installer 5.0 x64, compressed cabinet, per-user non-elevated)
            uint hSum = 0;
            try
            {
                Check(MsiGetSummaryInformationW(hDb, null, 20, out hSum), "MsiGetSummaryInformationW");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_CODEPAGE, VT_I2, 1252, IntPtr.Zero, null), "PID_CODEPAGE");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_TITLE, VT_LPSTR, 0, IntPtr.Zero, "Installation Database"), "PID_TITLE");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_SUBJECT, VT_LPSTR, 0, IntPtr.Zero, "Milu - Taskbar Virtual Cat Pet"), "PID_SUBJECT");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_AUTHOR, VT_LPSTR, 0, IntPtr.Zero, "bagpotato"), "PID_AUTHOR");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_KEYWORDS, VT_LPSTR, 0, IntPtr.Zero, "Installer, MSI, Virtual Pet, Rust"), "PID_KEYWORDS");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_COMMENTS, VT_LPSTR, 0, IntPtr.Zero, "Installs Milu desktop taskbar virtual pet."), "PID_COMMENTS");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_TEMPLATE, VT_LPSTR, 0, IntPtr.Zero, "x64;1033"), "PID_TEMPLATE");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_REVNUMBER, VT_LPSTR, 0, IntPtr.Zero, packageCode), "PID_REVNUMBER");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_PAGECOUNT, VT_I4, 500, IntPtr.Zero, null), "PID_PAGECOUNT");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_WORDCOUNT, VT_I4, 10, IntPtr.Zero, null), "PID_WORDCOUNT");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_APPNAME, VT_LPSTR, 0, IntPtr.Zero, "Windows Installer"), "PID_APPNAME");
                Check(MsiSummaryInfoSetPropertyW(hSum, PID_SECURITY, VT_I4, 2, IntPtr.Zero, null), "PID_SECURITY");
                Check(MsiSummaryInfoPersist(hSum), "MsiSummaryInfoPersist");
            }
            finally
            {
                if (hSum != 0) MsiCloseHandle(hSum);
            }

            Check(MsiDatabaseCommit(hDb), "MsiDatabaseCommit");
        }
        finally
        {
            if (hDb != 0) MsiCloseHandle(hDb);
        }
    }
}
'@

        Add-Type -TypeDefinition $CSharpSource -Language CSharp
        [MiluMsiBuilder]::WriteCatIcon($IcoPath)
        [MiluMsiBuilder]::Build($MsiOutPath, $ExePath, $CabPath, $IcoPath, $ProductVersion)

        $msiFile = Get-Item $MsiOutPath
        Write-Host ("Created {0} ({1} bytes)" -f $msiFile.FullName, $msiFile.Length) -ForegroundColor Green
    }
    finally {
        Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $WorkDir
    }
}
finally {
    if ($CleanTarget) {
        $TargetDir = Join-Path $RootDir "target"
        if (Test-Path $TargetDir) {
            Remove-Item -Recurse -Force -ErrorAction SilentlyContinue $TargetDir
        }
    }
    Pop-Location
}
