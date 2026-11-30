using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Net;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Windows.Forms;
using Microsoft.Win32;

namespace TerminosSetup
{
    internal static class Program
    {
        internal const string AppName = "terminOS";
        internal const string AppVersion = "0.1.0";
        internal const string Publisher = "Partha Pratim Dey";
        internal const string RepoSlug = "parthasdey2304/terminos";
        internal const string RunRegKey = @"Software\Microsoft\Windows\CurrentVersion\Run";
        internal const string EnvRegKey = @"Environment";
        internal const string UninstallRegKey = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\terminOS";

        [DllImport("user32.dll", SetLastError = true, CharSet = CharSet.Auto)]
        private static extern IntPtr SendMessageTimeout(
            IntPtr hWnd, uint Msg, UIntPtr wParam, string lParam,
            uint fuFlags, uint uTimeout, out UIntPtr lpdwResult);

        [STAThread]
        private static int Main(string[] args)
        {
            Application.EnableVisualStyles();
            Application.SetCompatibleTextRenderingDefault(false);

            bool silent = false;
            bool uninstall = false;
            bool? autostartArg = null;
            bool addPath = true;
            bool desktopShortcut = true;
            string installDir = DefaultInstallDir();
            string apiKey = "";

            foreach (string raw in args)
            {
                string a = raw.Trim();
                string lower = a.ToLowerInvariant();
                if (lower == "/s" || lower == "-s" || lower == "--silent" || lower == "/quiet")
                {
                    silent = true;
                }
                else if (lower == "/uninstall" || lower == "--uninstall")
                {
                    uninstall = true;
                }
                else if (lower == "--autostart")
                {
                    autostartArg = true;
                }
                else if (lower == "--no-autostart")
                {
                    autostartArg = false;
                }
                else if (lower == "--no-path")
                {
                    addPath = false;
                }
                else if (lower == "--no-shortcut")
                {
                    desktopShortcut = false;
                }
                else if (lower.StartsWith("/d="))
                {
                    installDir = a.Substring(3).Trim('"');
                }
                else if (lower.StartsWith("--dir="))
                {
                    installDir = a.Substring(6).Trim('"');
                }
                else if (lower.StartsWith("--api-key="))
                {
                    apiKey = a.Substring(10);
                }
            }

            if (silent)
            {
                try
                {
                    if (uninstall)
                    {
                        Uninstall(installDir);
                    }
                    else
                    {
                        Install(installDir, apiKey, addPath, autostartArg ?? false, desktopShortcut, _ => { });
                    }
                    return 0;
                }
                catch (Exception ex)
                {
                    Console.Error.WriteLine("Terminos setup failed: " + ex.Message);
                    return 1;
                }
            }

            using (var form = new SetupForm(installDir, autostartArg ?? true, uninstall))
            {
                Application.Run(form);
            }
            return 0;
        }

        internal static string DefaultInstallDir()
        {
            string local = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            if (string.IsNullOrEmpty(local))
            {
                local = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
            }
            return Path.Combine(local, "Terminos", "bin");
        }

        internal static string CredentialsPath()
        {
            string appData = Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData);
            return Path.Combine(appData, "terminos", "credentials");
        }

        internal static string LoadExistingApiKey()
        {
            try
            {
                string path = CredentialsPath();
                if (!File.Exists(path)) return "";
                foreach (string line in File.ReadAllLines(path))
                {
                    string t = line.Trim();
                    if (t.StartsWith("GEMINI_API_KEY="))
                    {
                        return t.Substring("GEMINI_API_KEY=".Length).Trim().Trim('"');
                    }
                }
            }
            catch { }
            return "";
        }

        internal static void SaveApiKey(string apiKey)
        {
            if (string.IsNullOrWhiteSpace(apiKey)) return;
            string path = CredentialsPath();
            Directory.CreateDirectory(Path.GetDirectoryName(path));
            File.WriteAllText(path, "GEMINI_API_KEY=" + apiKey.Trim() + Environment.NewLine, new UTF8Encoding(false));
        }

        internal static void Install(
            string installDir,
            string apiKey,
            bool addToPath,
            bool autostart,
            bool desktopShortcut,
            Action<string> progress)
        {
            if (string.IsNullOrWhiteSpace(installDir))
            {
                throw new ArgumentException("Install directory cannot be empty.");
            }

            installDir = Path.GetFullPath(installDir.Trim());
            Directory.CreateDirectory(installDir);

            string targetCore = Path.Combine(installDir, "terminos-core.exe");
            string targetExe = Path.Combine(installDir, "terminos.exe");
            string targetSetup = Path.Combine(installDir, "terminos-setup.exe");

            progress("Locating Terminos binary...");
            bool copied = TryCopyPayloadBinary(targetCore, progress);
            if (!copied)
            {
                throw new InvalidOperationException(
                    "Could not locate terminos-core.exe locally or from GitHub releases. " +
                    "Place terminos-core.exe next to terminos-setup.exe or check your internet connection.");
            }

            progress("Installing terminos.exe launcher...");
            File.Copy(targetCore, targetExe, true);

            try
            {
                string selfPath = Assembly.GetExecutingAssembly().Location;
                if (!string.IsNullOrEmpty(selfPath) &&
                    !string.Equals(Path.GetFullPath(selfPath), Path.GetFullPath(targetSetup), StringComparison.OrdinalIgnoreCase))
                {
                    File.Copy(selfPath, targetSetup, true);
                }
            }
            catch { }

            if (!string.IsNullOrWhiteSpace(apiKey))
            {
                progress("Saving Gemini API key to %APPDATA%\\terminos\\credentials...");
                SaveApiKey(apiKey);
            }

            if (addToPath)
            {
                progress("Adding install directory to user PATH...");
                AddToUserPath(installDir);
            }

            progress("Updating Windows startup configuration...");
            SetAutostart(autostart, targetExe);

            if (desktopShortcut)
            {
                progress("Creating Desktop shortcut...");
                CreateShortcut(
                    Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Terminos.lnk"),
                    targetExe,
                    installDir,
                    "Launch Terminos Terminal Agent");
            }

            progress("Registering uninstaller...");
            RegisterUninstaller(installDir, targetSetup, targetExe);
            progress("Done! Terminos installed to " + installDir);
        }

        private static bool TryCopyPayloadBinary(string targetCore, Action<string> progress)
        {
            string exeDir = Path.GetDirectoryName(Assembly.GetExecutingAssembly().Location) ?? Environment.CurrentDirectory;
            string[] candidates = new[]
            {
                Path.Combine(exeDir, "terminos-core.exe"),
                Path.Combine(exeDir, "terminos.exe"),
                Path.Combine(Environment.CurrentDirectory, "terminos-core.exe"),
                Path.Combine(Environment.CurrentDirectory, "target", "release", "terminos-core.exe"),
                Path.Combine(Environment.CurrentDirectory, "target-win", "release", "terminos-core.exe")
            };

            foreach (string src in candidates)
            {
                if (File.Exists(src))
                {
                    if (!string.Equals(Path.GetFullPath(src), Path.GetFullPath(targetCore), StringComparison.OrdinalIgnoreCase))
                    {
                        File.Copy(src, targetCore, true);
                    }
                    return true;
                }
            }

            // Try embedded resource if packaged as a single-file installer.
            Assembly asm = Assembly.GetExecutingAssembly();
            foreach (string resName in asm.GetManifestResourceNames())
            {
                if (resName.EndsWith("terminos-core.exe", StringComparison.OrdinalIgnoreCase))
                {
                    using (Stream s = asm.GetManifestResourceStream(resName))
                    using (FileStream fs = File.Create(targetCore))
                    {
                        if (s != null)
                        {
                            s.CopyTo(fs);
                            return true;
                        }
                    }
                }
            }

            // Fallback: download official release asset from GitHub.
            progress("Downloading terminos-core.exe from GitHub Releases...");
            try
            {
                ServicePointManager.SecurityProtocol = (SecurityProtocolType)3072 | SecurityProtocolType.Tls12;
                string url = "https://github.com/" + RepoSlug + "/releases/latest/download/terminos-core-windows-x86_64.exe";
                using (var wc = new WebClient())
                {
                    wc.Headers.Add("User-Agent", "TerminosSetup/0.1");
                    wc.DownloadFile(url, targetCore);
                }
                return File.Exists(targetCore) && new FileInfo(targetCore).Length > 0;
            }
            catch
            {
                return false;
            }
        }

        internal static void Uninstall(string installDir)
        {
            if (string.IsNullOrWhiteSpace(installDir))
            {
                installDir = DefaultInstallDir();
            }

            SetAutostart(false, "");
            RemoveFromUserPath(installDir);

            try
            {
                string lnk = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Terminos.lnk");
                if (File.Exists(lnk)) File.Delete(lnk);
            }
            catch { }

            try
            {
                Registry.CurrentUser.DeleteSubKeyTree(UninstallRegKey, false);
            }
            catch { }

            foreach (string name in new[] { "terminos.exe", "terminos-core.exe" })
            {
                try
                {
                    string p = Path.Combine(installDir, name);
                    if (File.Exists(p)) File.Delete(p);
                }
                catch { }
            }
        }

        private static void AddToUserPath(string dir)
        {
            using (RegistryKey key = Registry.CurrentUser.OpenSubKey(EnvRegKey, true) ?? Registry.CurrentUser.CreateSubKey(EnvRegKey))
            {
                string current = (key.GetValue("Path", "", RegistryValueOptions.DoNotExpandEnvironmentNames) ?? "").ToString();
                string[] parts = current.Split(new[] { ';' }, StringSplitOptions.RemoveEmptyEntries);
                foreach (string p in parts)
                {
                    if (string.Equals(p.Trim().TrimEnd('\\'), dir.TrimEnd('\\'), StringComparison.OrdinalIgnoreCase))
                    {
                        return;
                    }
                }
                string updated = string.IsNullOrEmpty(current) ? dir : current.TrimEnd(';') + ";" + dir;
                key.SetValue("Path", updated, RegistryValueKind.ExpandString);
            }
            BroadcastEnvChange();
        }

        private static void RemoveFromUserPath(string dir)
        {
            using (RegistryKey key = Registry.CurrentUser.OpenSubKey(EnvRegKey, true))
            {
                if (key == null) return;
                string current = (key.GetValue("Path", "", RegistryValueOptions.DoNotExpandEnvironmentNames) ?? "").ToString();
                var kept = new System.Collections.Generic.List<string>();
                foreach (string p in current.Split(new[] { ';' }, StringSplitOptions.RemoveEmptyEntries))
                {
                    if (!string.Equals(p.Trim().TrimEnd('\\'), dir.TrimEnd('\\'), StringComparison.OrdinalIgnoreCase))
                    {
                        kept.Add(p);
                    }
                }
                key.SetValue("Path", string.Join(";", kept.ToArray()), RegistryValueKind.ExpandString);
            }
            BroadcastEnvChange();
        }

        private static void SetAutostart(bool enable, string targetExe)
        {
            using (RegistryKey key = Registry.CurrentUser.OpenSubKey(RunRegKey, true) ?? Registry.CurrentUser.CreateSubKey(RunRegKey))
            {
                if (enable && !string.IsNullOrEmpty(targetExe))
                {
                    key.SetValue("Terminos", "\"" + targetExe + "\"", RegistryValueKind.String);
                }
                else
                {
                    key.DeleteValue("Terminos", false);
                }
            }
        }

        private static void RegisterUninstaller(string installDir, string targetSetup, string targetExe)
        {
            using (RegistryKey key = Registry.CurrentUser.CreateSubKey(UninstallRegKey))
            {
                if (key == null) return;
                key.SetValue("DisplayName", AppName);
                key.SetValue("DisplayVersion", AppVersion);
                key.SetValue("Publisher", Publisher);
                key.SetValue("InstallLocation", installDir);
                key.SetValue("DisplayIcon", targetExe);
                key.SetValue("UninstallString", "\"" + targetSetup + "\" --uninstall --dir=\"" + installDir + "\"");
                key.SetValue("QuietUninstallString", "\"" + targetSetup + "\" /S --uninstall --dir=\"" + installDir + "\"");
                key.SetValue("NoModify", 1, RegistryValueKind.DWord);
                key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
            }
        }

        private static void CreateShortcut(string shortcutPath, string targetPath, string workDir, string desc)
        {
            try
            {
                Type shellType = Type.GetTypeFromProgID("WScript.Shell");
                if (shellType == null) return;
                object shell = Activator.CreateInstance(shellType);
                object shortcut = shellType.InvokeMember("CreateShortcut", BindingFlags.InvokeMethod, null, shell, new object[] { shortcutPath });
                Type scType = shortcut.GetType();
                scType.InvokeMember("TargetPath", BindingFlags.SetProperty, null, shortcut, new object[] { targetPath });
                scType.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, shortcut, new object[] { workDir });
                scType.InvokeMember("Description", BindingFlags.SetProperty, null, shortcut, new object[] { desc });
                scType.InvokeMember("Save", BindingFlags.InvokeMethod, null, shortcut, null);
            }
            catch { }
        }

        private static void BroadcastEnvChange()
        {
            UIntPtr res;
            SendMessageTimeout(new IntPtr(0xFFFF), 0x001A, UIntPtr.Zero, "Environment", 0x0002, 2000, out res);
        }
    }

    internal sealed class SetupForm : Form
    {
        private readonly TextBox _dirBox;
        private readonly TextBox _apiKeyBox;
        private readonly CheckBox _addPathBox;
        private readonly CheckBox _autostartBox;
        private readonly CheckBox _shortcutBox;
        private readonly Label _statusLabel;
        private readonly ProgressBar _progressBar;
        private readonly Button _installBtn;
        private readonly Button _uninstallBtn;

        public SetupForm(string initialDir, bool defaultAutostart, bool focusUninstall)
        {
            Text = "terminOS Setup — Windows Native Installer";
            ClientSize = new Size(560, 390);
            FormBorderStyle = FormBorderStyle.FixedDialog;
            MaximizeBox = false;
            StartPosition = FormStartPosition.CenterScreen;
            BackColor = Color.FromArgb(18, 22, 32);
            ForeColor = Color.FromArgb(235, 240, 250);
            Font = new Font("Segoe UI", 9.5f);

            var title = new Label
            {
                Text = "terminOS // Native Windows Setup",
                Location = new Point(22, 18),
                Size = new Size(516, 28),
                Font = new Font("Segoe UI Semibold", 13.5f),
                ForeColor = Color.FromArgb(90, 210, 255)
            };
            var subtitle = new Label
            {
                Text = "Runs Linux & PowerShell commands natively on Windows (no WSL required, <50 MB RAM).",
                Location = new Point(24, 48),
                Size = new Size(512, 20),
                ForeColor = Color.FromArgb(170, 180, 200)
            };

            var dirLabel = new Label
            {
                Text = "Install Directory:",
                Location = new Point(24, 84),
                Size = new Size(200, 20)
            };
            _dirBox = new TextBox
            {
                Text = initialDir,
                Location = new Point(24, 108),
                Size = new Size(418, 26),
                BackColor = Color.FromArgb(30, 36, 52),
                ForeColor = Color.White,
                BorderStyle = BorderStyle.FixedSingle
            };
            var browseBtn = new Button
            {
                Text = "Browse...",
                Location = new Point(450, 107),
                Size = new Size(86, 28),
                FlatStyle = FlatStyle.Flat,
                BackColor = Color.FromArgb(42, 50, 72)
            };
            browseBtn.Click += (s, e) =>
            {
                using (var dlg = new FolderBrowserDialog())
                {
                    dlg.SelectedPath = _dirBox.Text;
                    dlg.Description = "Choose where to install Terminos";
                    if (dlg.ShowDialog(this) == DialogResult.OK)
                    {
                        _dirBox.Text = dlg.SelectedPath;
                    }
                }
            };

            var keyLabel = new Label
            {
                Text = "Gemini API Key (optional — stored in %APPDATA%\\terminos\\credentials):",
                Location = new Point(24, 146),
                Size = new Size(512, 20)
            };
            _apiKeyBox = new TextBox
            {
                Text = Program.LoadExistingApiKey(),
                UseSystemPasswordChar = true,
                Location = new Point(24, 170),
                Size = new Size(512, 26),
                BackColor = Color.FromArgb(30, 36, 52),
                ForeColor = Color.White,
                BorderStyle = BorderStyle.FixedSingle
            };

            _addPathBox = new CheckBox
            {
                Text = "Add terminOS to user PATH (recommended)",
                Checked = true,
                Location = new Point(24, 210),
                Size = new Size(512, 24)
            };
            _autostartBox = new CheckBox
            {
                Text = "Autostart terminOS automatically when turning on Windows",
                Checked = defaultAutostart,
                Location = new Point(24, 236),
                Size = new Size(512, 24)
            };
            _shortcutBox = new CheckBox
            {
                Text = "Create Desktop shortcut",
                Checked = true,
                Location = new Point(24, 262),
                Size = new Size(512, 24)
            };

            _progressBar = new ProgressBar
            {
                Location = new Point(24, 298),
                Size = new Size(512, 14),
                Style = ProgressBarStyle.Continuous
            };
            _statusLabel = new Label
            {
                Text = focusUninstall ? "Ready to uninstall terminOS." : "Ready to install terminOS.",
                Location = new Point(24, 318),
                Size = new Size(512, 20),
                ForeColor = Color.FromArgb(165, 220, 180)
            };

            _installBtn = new Button
            {
                Text = "Install",
                Location = new Point(268, 346),
                Size = new Size(88, 30),
                FlatStyle = FlatStyle.Flat,
                BackColor = Color.FromArgb(30, 125, 220),
                ForeColor = Color.White
            };
            _installBtn.Click += OnInstallClick;

            _uninstallBtn = new Button
            {
                Text = "Uninstall",
                Location = new Point(364, 346),
                Size = new Size(88, 30),
                FlatStyle = FlatStyle.Flat,
                BackColor = Color.FromArgb(65, 50, 58)
            };
            _uninstallBtn.Click += OnUninstallClick;

            var cancelBtn = new Button
            {
                Text = "Close",
                Location = new Point(460, 346),
                Size = new Size(76, 30),
                FlatStyle = FlatStyle.Flat,
                BackColor = Color.FromArgb(42, 50, 72)
            };
            cancelBtn.Click += (s, e) => Close();

            Controls.AddRange(new Control[]
            {
                title, subtitle, dirLabel, _dirBox, browseBtn,
                keyLabel, _apiKeyBox, _addPathBox, _autostartBox, _shortcutBox,
                _progressBar, _statusLabel, _installBtn, _uninstallBtn, cancelBtn
            });
        }

        private void OnInstallClick(object sender, EventArgs e)
        {
            _installBtn.Enabled = false;
            _uninstallBtn.Enabled = false;
            _progressBar.Value = 20;
            try
            {
                Program.Install(
                    _dirBox.Text,
                    _apiKeyBox.Text,
                    _addPathBox.Checked,
                    _autostartBox.Checked,
                    _shortcutBox.Checked,
                    msg =>
                    {
                        _statusLabel.Text = msg;
                        _progressBar.Value = Math.Min(95, _progressBar.Value + 12);
                        Application.DoEvents();
                    });
                _progressBar.Value = 100;
                MessageBox.Show(
                    this,
                    "terminOS was installed to:\n" + _dirBox.Text + "\n\nOpen a new terminal and run: terminos",
                    "terminOS Installed",
                    MessageBoxButtons.OK,
                    MessageBoxIcon.Information);
            }
            catch (Exception ex)
            {
                _progressBar.Value = 0;
                _statusLabel.ForeColor = Color.FromArgb(255, 130, 130);
                _statusLabel.Text = "Error: " + ex.Message;
                MessageBox.Show(this, ex.Message, "Install Error", MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
            finally
            {
                _installBtn.Enabled = true;
                _uninstallBtn.Enabled = true;
            }
        }

        private void OnUninstallClick(object sender, EventArgs e)
        {
            _installBtn.Enabled = false;
            _uninstallBtn.Enabled = false;
            try
            {
                Program.Uninstall(_dirBox.Text);
                _progressBar.Value = 100;
                _statusLabel.Text = "terminOS uninstalled cleanly.";
                MessageBox.Show(this, "terminOS was removed from PATH, startup, and install directory.", "terminOS Uninstalled", MessageBoxButtons.OK, MessageBoxIcon.Information);
            }
            catch (Exception ex)
            {
                MessageBox.Show(this, ex.Message, "Uninstall Error", MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
            finally
            {
                _installBtn.Enabled = true;
                _uninstallBtn.Enabled = true;
            }
        }
    }
}
