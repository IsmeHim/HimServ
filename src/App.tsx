import { useEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import {
  AlertTriangle,
  ArrowUpCircle,
  ChevronDown,
  ChevronUp,
  Database,
  ExternalLink,
  FolderCog,
  FolderOpen,
  Globe,
  Loader2,
  Mail,
  Play,
  RefreshCw,
  Server,
  Square,
  Terminal,
  Trash2,
  X,
} from "lucide-react";
import type {
  LogEntry,
  ServiceId,
  ServiceStatusInfo,
  SystemSnapshot,
  UpdateInfo,
} from "./types";

const GITHUB_LATEST_RELEASE_API =
  "https://api.github.com/repos/IsmeHim/HimServ/releases/latest";

function isNewerVersion(latestTag: string, currentVersion: string): boolean {
  const parse = (v: string) =>
    v
      .trim()
      .replace(/^v\.?/i, "")
      .split("-")[0]
      .split(".")
      .map((n) => parseInt(n, 10) || 0);

  const a = parse(latestTag);
  const b = parse(currentVersion);
  const len = Math.max(a.length, b.length);
  for (let i = 0; i < len; i++) {
    const av = a[i] ?? 0;
    const bv = b[i] ?? 0;
    if (av > bv) return true;
    if (av < bv) return false;
  }
  return false;
}

const SERVICE_META: Record<
  ServiceId,
  {
    subtitle: string;
    accent: string;
    iconBg: string;
  }
> = {
  apache: {
    subtitle: "HTTP Web Server + PHP 8",
    accent: "text-sky-400",
    iconBg: "bg-sky-500/15 border-sky-400/25 text-sky-300",
  },
  mysql: {
    subtitle: "Relational Database Engine",
    accent: "text-amber-400",
    iconBg: "bg-amber-500/15 border-amber-400/25 text-amber-300",
  },
  mailpit: {
    subtitle: "Local SMTP Catcher & Inbox",
    accent: "text-fuchsia-400",
    iconBg: "bg-fuchsia-500/15 border-fuchsia-400/25 text-fuchsia-300",
  },
};

function ServiceIcon({ id }: { id: ServiceId }) {
  switch (id) {
    case "apache":
      return <Server className="w-4 h-4" />;
    case "mysql":
      return <Database className="w-4 h-4" />;
    case "mailpit":
      return <Mail className="w-4 h-4" />;
  }
}

export default function App() {
  const [snapshot, setSnapshot] = useState<SystemSnapshot | null>(null);
  const [logs, setLogs] = useState<LogEntry[]>([]);
  const [busyServices, setBusyServices] = useState<Record<string, boolean>>({});
  const [busyAll, setBusyAll] = useState(false);
  const [logOpen, setLogOpen] = useState(false);
  const [alertMessage, setAlertMessage] = useState<string | null>(null);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const logEndRef = useRef<HTMLDivElement | null>(null);
  const updateCheckedRef = useRef(false);

  const loadInitialState = async () => {
    try {
      const [statusData, logData] = await Promise.all([
        invoke<SystemSnapshot>("get_status"),
        invoke<LogEntry[]>("get_logs"),
      ]);
      setSnapshot(statusData);
      setLogs(logData);
    } catch (err) {
      setAlertMessage(String(err));
    }
  };

  useEffect(() => {
    void loadInitialState();

    const unlistenLog = listen<LogEntry>("himserv://log", (event) => {
      setLogs((prev) => {
        const next = [...prev, event.payload];
        return next.length > 500 ? next.slice(next.length - 500) : next;
      });
    });

    const unlistenStatus = listen<SystemSnapshot>("himserv://status", (event) => {
      setSnapshot(event.payload);
    });

    // Periodic lightweight status sync to catch externally exited processes
    const poll = setInterval(() => {
      invoke<SystemSnapshot>("get_status")
        .then(setSnapshot)
        .catch(() => {});
    }, 3500);

    return () => {
      clearInterval(poll);
      unlistenLog.then((fn) => fn()).catch(() => {});
      unlistenStatus.then((fn) => fn()).catch(() => {});
    };
  }, []);

  useEffect(() => {
    if (!snapshot?.app_version || updateCheckedRef.current) return;
    updateCheckedRef.current = true;

    const currentVer = snapshot.app_version;
    fetch(GITHUB_LATEST_RELEASE_API, {
      headers: { Accept: "application/vnd.github+json" },
    })
      .then((res) => (res.ok ? res.json() : null))
      .then(
        (
          data: {
            tag_name?: string;
            html_url?: string;
            assets?: { name?: string; browser_download_url?: string }[];
          } | null
        ) => {
          if (!data?.tag_name) return;
          if (!isNewerVersion(data.tag_name, currentVer)) return;

          const exeAsset = (data.assets ?? []).find((a) => {
            const lower = (a.name ?? "").toLowerCase();
            return lower.endsWith(".exe") && !lower.includes("setup");
          });

          setUpdateInfo({
            latestVersion: data.tag_name.startsWith("v")
              ? data.tag_name
              : `v${data.tag_name}`,
            downloadUrl:
              exeAsset?.browser_download_url ??
              data.html_url ??
              "https://github.com/IsmeHim/HimServ/releases/latest",
          });
        }
      )
      .catch(() => {
        // Silent ignore when offline
      });
  }, [snapshot?.app_version]);

  useEffect(() => {
    if (logOpen && logEndRef.current) {
      logEndRef.current.scrollIntoView({ behavior: "smooth" });
    }
  }, [logs, logOpen]);

  const handleToggleService = async (svc: ServiceStatusInfo) => {
    setAlertMessage(null);
    setBusyServices((prev) => ({ ...prev, [svc.id]: true }));
    try {
      const cmd = svc.running ? "stop_service" : "start_service";
      const next = await invoke<SystemSnapshot>(cmd, { service: svc.id });
      setSnapshot(next);
    } catch (err) {
      setAlertMessage(String(err));
      setLogOpen(true);
    } finally {
      setBusyServices((prev) => ({ ...prev, [svc.id]: false }));
    }
  };

  const handleReloadApache = async () => {
    setAlertMessage(null);
    setBusyServices((prev) => ({ ...prev, apache: true }));
    try {
      const next = await invoke<SystemSnapshot>("reload_apache");
      setSnapshot(next);
    } catch (err) {
      setAlertMessage(String(err));
      setLogOpen(true);
    } finally {
      setBusyServices((prev) => ({ ...prev, apache: false }));
    }
  };

  const handleToggleAll = async () => {
    if (!snapshot) return;
    setAlertMessage(null);
    setBusyAll(true);
    try {
      const cmd = snapshot.any_running ? "stop_all" : "start_all";
      const next = await invoke<SystemSnapshot>(cmd);
      setSnapshot(next);
    } catch (err) {
      setAlertMessage(String(err));
      setLogOpen(true);
      await loadInitialState();
    } finally {
      setBusyAll(false);
    }
  };

  const handleChooseRootPath = async () => {
    setAlertMessage(null);
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: "เลือกโฟลเดอร์หลักของ HimServ (Portable Root)",
        defaultPath: snapshot?.root_path,
      });
      if (typeof selected === "string" && selected.length > 0) {
        const next = await invoke<SystemSnapshot>("set_root_path", { path: selected });
        setSnapshot(next);
      }
    } catch (err) {
      setAlertMessage(String(err));
    }
  };

  const handleOpenUrl = async (url: string) => {
    try {
      await invoke("open_quick_url", { url });
    } catch (err) {
      setAlertMessage(String(err));
    }
  };

  const handleOpenWww = async () => {
    try {
      await invoke("open_www_folder");
    } catch (err) {
      setAlertMessage(String(err));
    }
  };

  const handleOpenTerminal = async () => {
    try {
      await invoke("open_terminal");
    } catch (err) {
      setAlertMessage(String(err));
    }
  };

  const handleClearLogs = async () => {
    try {
      await invoke("clear_logs");
      setLogs([]);
    } catch {
      // ignore
    }
  };

  const anyRunning = snapshot?.any_running ?? false;
  const latestLog = logs[logs.length - 1];

  return (
    <div className="h-screen w-screen flex flex-col bg-[#0d1117] text-slate-100 overflow-hidden select-none">
      {/* Subtle ambient top gradient glow */}
      <div className="pointer-events-none fixed inset-x-0 top-0 h-28 bg-gradient-to-b from-indigo-500/10 via-emerald-500/5 to-transparent" />

      {/* Header */}
      <header className="relative z-10 px-4 pt-3.5 pb-3 border-b border-slate-800/80 bg-[#111620]/90 backdrop-blur-md">
        <div className="flex items-center justify-between gap-3">
          {/* Brand + Root Path */}
          <div className="flex items-center gap-3 min-w-0">
            <div className="w-10 h-10 rounded-2xl overflow-hidden shadow-lg shadow-sky-500/20 shrink-0 ring-1 ring-white/10">
              <img
                src="/himserv-logo.png"
                alt="HimServ Logo"
                className="w-full h-full object-cover"
              />
            </div>

            <div className="min-w-0">
              <div className="flex items-center gap-1.5">
                <h1 className="text-base font-bold tracking-tight bg-gradient-to-r from-white via-indigo-100 to-emerald-200 bg-clip-text text-transparent">
                  HimServ
                </h1>
                {snapshot?.app_version && (
                  <span className="px-1.5 py-0.5 text-[10px] font-mono font-semibold rounded-full bg-sky-500/15 text-sky-300 border border-sky-400/25">
                    v{snapshot.app_version}
                  </span>
                )}
                <span className="px-1.5 py-0.5 text-[10px] font-semibold rounded-full bg-indigo-500/15 text-indigo-300 border border-indigo-400/25">
                  Portable
                </span>
              </div>

              <button
                onClick={handleChooseRootPath}
                title={`เปลี่ยนโฟลเดอร์หลัก (${snapshot?.root_path ?? "..."})`}
                className="btn-tactile mt-0.5 max-w-[330px] flex items-center gap-1.5 text-[11px] text-slate-400 hover:text-indigo-200 bg-slate-800/60 hover:bg-slate-800 border border-slate-700/60 hover:border-indigo-400/40 rounded-lg px-2 py-0.5 cursor-pointer"
              >
                <FolderCog className="w-3 h-3 text-indigo-400 shrink-0" />
                <span className="truncate font-mono">
                  {snapshot?.root_path ?? "กำลังโหลด..."}
                </span>
              </button>
            </div>
          </div>

          {/* Right Header Buttons: Optional Update Pill + Primary Start/Stop All */}
          <div className="flex items-center gap-2 shrink-0">
            {updateInfo && (
              <button
                onClick={() => handleOpenUrl(updateInfo.downloadUrl)}
                title={`มีเวอร์ชันใหม่ ${updateInfo.latestVersion} — คลิกเพื่อดาวน์โหลดอัปเดต`}
                className="btn-tactile flex items-center gap-1.5 px-3 py-2 rounded-2xl text-[11px] font-bold bg-gradient-to-b from-amber-400 to-orange-500 hover:from-amber-300 hover:to-orange-400 text-slate-950 shadow-[0_3px_0_#9a3412,0_6px_16px_rgba(249,115,22,0.28)] active:shadow-none cursor-pointer"
              >
                <ArrowUpCircle className="w-3.5 h-3.5" />
                <span>อัปเดต {updateInfo.latestVersion}</span>
              </button>
            )}

            <button
              onClick={handleToggleAll}
              disabled={busyAll || !snapshot}
              className={`btn-tactile shrink-0 flex items-center gap-2 px-4 py-2 rounded-2xl text-xs font-bold tracking-wide cursor-pointer disabled:opacity-60 disabled:cursor-not-allowed ${
                anyRunning
                  ? "bg-gradient-to-b from-rose-500 to-rose-600 hover:from-rose-400 hover:to-rose-500 text-white shadow-[0_3px_0_#9f1239,0_8px_20px_rgba(244,63,94,0.28)] active:shadow-none"
                  : "bg-gradient-to-b from-emerald-400 to-emerald-600 hover:from-emerald-300 hover:to-emerald-500 text-slate-950 shadow-[0_3px_0_#065f46,0_8px_20px_rgba(16,185,129,0.28)] active:shadow-none"
              }`}
            >
              {busyAll ? (
                <Loader2 className="w-4 h-4 animate-spin" />
              ) : anyRunning ? (
                <Square className="w-3.5 h-3.5 fill-current" />
              ) : (
                <Play className="w-3.5 h-3.5 fill-current" />
              )}
              <span>{anyRunning ? "Stop All" : "Start All"}</span>
            </button>
          </div>
        </div>
      </header>

      {/* Inline Alert Banner (Port conflict / Missing binary) */}
      {alertMessage && (
        <div className="mx-4 mt-2.5 px-3 py-2 rounded-xl bg-rose-500/12 border border-rose-500/30 flex items-start justify-between gap-2 text-xs text-rose-200">
          <div className="flex items-start gap-2 min-w-0">
            <AlertTriangle className="w-4 h-4 text-rose-400 shrink-0 mt-0.5" />
            <span className="leading-snug break-words">{alertMessage}</span>
          </div>
          <button
            onClick={() => setAlertMessage(null)}
            className="text-rose-300/70 hover:text-rose-100 p-0.5 rounded-md cursor-pointer"
          >
            <X className="w-3.5 h-3.5" />
          </button>
        </div>
      )}

      {/* Main Service Status List */}
      <main className="flex-1 overflow-y-auto himserv-scroll px-4 py-3 space-y-2.5">
        {(snapshot?.services ?? []).map((svc) => {
          const meta = SERVICE_META[svc.id];
          const isBusy = Boolean(busyServices[svc.id]) || busyAll;

          return (
            <div
              key={svc.id}
              className={`group rounded-2xl px-3.5 py-2.5 border transition-all duration-200 flex items-center justify-between gap-3 ${
                svc.running
                  ? "bg-[#141c28] border-emerald-500/30 shadow-[0_0_24px_rgba(16,185,129,0.06)]"
                  : "bg-[#131822]/90 border-slate-800/90 hover:border-slate-700/80"
              }`}
            >
              {/* Left: Status LED + Icon + Name + Port/PID */}
              <div className="flex items-center gap-3 min-w-0">
                {/* Status LED */}
                <div className="relative flex items-center justify-center w-3 h-3 shrink-0">
                  {svc.running && (
                    <span className="absolute inline-flex h-full w-full rounded-full bg-emerald-400 opacity-60 animate-ping" />
                  )}
                  <span
                    className={`relative inline-flex rounded-full h-2.5 w-2.5 ${
                      svc.running
                        ? "bg-emerald-400 shadow-[0_0_8px_#34d399]"
                        : "bg-slate-600"
                    }`}
                  />
                </div>

                {/* Service Icon */}
                <div
                  className={`w-8 h-8 rounded-xl border flex items-center justify-center shrink-0 ${meta.iconBg}`}
                >
                  <ServiceIcon id={svc.id} />
                </div>

                {/* Info */}
                <div className="min-w-0">
                  <div className="flex items-center gap-2 flex-wrap">
                    <span className="font-semibold text-sm text-slate-100">
                      {svc.name}
                    </span>

                    {/* Port Pills */}
                    <div className="flex items-center gap-1">
                      {svc.ports.map((port) => (
                        <span
                          key={port}
                          className="px-1.5 py-0.5 text-[10px] font-mono rounded-md bg-slate-800/90 text-slate-300 border border-slate-700/70"
                        >
                          :{port}
                        </span>
                      ))}
                    </div>

                    {/* PID Pill */}
                    {svc.running && svc.pid !== null && (
                      <span className="px-1.5 py-0.5 text-[10px] font-mono rounded-md bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                        PID {svc.pid}
                      </span>
                    )}

                    {/* Missing binary hint */}
                    {!svc.binary_found && (
                      <span
                        title={`ไม่พบไฟล์: ${svc.binary_path}`}
                        className="px-1.5 py-0.5 text-[10px] rounded-md bg-amber-500/12 text-amber-300 border border-amber-500/25"
                      >
                        ยังไม่พบไฟล์
                      </span>
                    )}
                  </div>

                  <p className="text-[11px] text-slate-400 truncate">
                    {svc.id === "apache"
                      ? snapshot?.php_version
                        ? `HTTP Web Server + PHP ${snapshot.php_version}`
                        : "HTTP Web Server + PHP"
                      : meta.subtitle}
                  </p>
                </div>
              </div>

              {/* Right: Quick Row Actions + Cute Toggle Switch */}
              <div className="flex items-center gap-2 shrink-0">
                {svc.id === "apache" && (
                  <button
                    onClick={handleReloadApache}
                    disabled={isBusy}
                    title="รีโหลดคอนฟิก Apache (httpd.conf)"
                    className="btn-tactile flex items-center gap-1 px-2.5 py-1.5 rounded-xl text-[11px] font-medium bg-slate-800/90 hover:bg-sky-500/20 text-slate-300 hover:text-sky-200 border border-slate-700/80 hover:border-sky-400/40 shadow-[0_2px_0_#0f172a] active:shadow-none cursor-pointer disabled:opacity-50"
                  >
                    <RefreshCw className={`w-3 h-3 ${isBusy ? "animate-spin" : ""}`} />
                    <span>Reload</span>
                  </button>
                )}

                {svc.id === "mysql" && (
                  <button
                    onClick={() => handleOpenUrl("http://localhost/phpmyadmin")}
                    title="เปิด phpMyAdmin"
                    className="btn-tactile flex items-center gap-1 px-2.5 py-1.5 rounded-xl text-[11px] font-medium bg-slate-800/90 hover:bg-amber-500/20 text-slate-300 hover:text-amber-200 border border-slate-700/80 hover:border-amber-400/40 shadow-[0_2px_0_#0f172a] active:shadow-none cursor-pointer"
                  >
                    <ExternalLink className="w-3 h-3" />
                    <span>Admin</span>
                  </button>
                )}

                {svc.id === "mailpit" && (
                  <button
                    onClick={() => handleOpenUrl("http://127.0.0.1:8025")}
                    title="เปิดกล่องจดหมาย Mailpit (http://127.0.0.1:8025)"
                    className="btn-tactile flex items-center gap-1 px-2.5 py-1.5 rounded-xl text-[11px] font-medium bg-slate-800/90 hover:bg-fuchsia-500/20 text-slate-300 hover:text-fuchsia-200 border border-slate-700/80 hover:border-fuchsia-400/40 shadow-[0_2px_0_#0f172a] active:shadow-none cursor-pointer"
                  >
                    <ExternalLink className="w-3 h-3" />
                    <span>8025</span>
                  </button>
                )}

                {/* Cute Tactile Switch */}
                <button
                  onClick={() => handleToggleService(svc)}
                  disabled={isBusy}
                  aria-label={`Toggle ${svc.name}`}
                  className={`btn-tactile relative inline-flex h-7 w-13 items-center rounded-full p-1 transition-colors cursor-pointer disabled:opacity-50 ${
                    svc.running
                      ? "bg-emerald-500 shadow-[inset_0_2px_4px_rgba(0,0,0,0.25),0_0_12px_rgba(16,185,129,0.35)]"
                      : "bg-slate-700/90 shadow-[inset_0_2px_4px_rgba(0,0,0,0.4)] hover:bg-slate-600/90"
                  }`}
                >
                  <span
                    className={`inline-flex h-5 w-5 items-center justify-center rounded-full bg-white shadow-md transform transition-transform duration-200 ${
                      svc.running ? "translate-x-6" : "translate-x-0"
                    }`}
                  >
                    {isBusy ? (
                      <Loader2 className="w-3 h-3 text-slate-700 animate-spin" />
                    ) : (
                      <span
                        className={`w-1.5 h-1.5 rounded-full ${
                          svc.running ? "bg-emerald-500" : "bg-slate-400"
                        }`}
                      />
                    )}
                  </span>
                </button>
              </div>
            </div>
          );
        })}
      </main>

      {/* Bottom Action Bar (6 Cute Tactile Buttons) */}
      <section className="px-4 py-2.5 border-t border-slate-800/80 bg-[#111620]/95">
        <div className="grid grid-cols-6 gap-2">
          <button
            onClick={handleToggleAll}
            disabled={busyAll || !snapshot}
            className={`btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl border text-[11px] font-semibold cursor-pointer disabled:opacity-50 ${
              anyRunning
                ? "bg-rose-500/15 hover:bg-rose-500/25 border-rose-500/35 text-rose-200 shadow-[0_3px_0_rgba(136,19,55,0.6)] active:shadow-none"
                : "bg-emerald-500/15 hover:bg-emerald-500/25 border-emerald-500/35 text-emerald-200 shadow-[0_3px_0_rgba(6,78,59,0.6)] active:shadow-none"
            }`}
          >
            {anyRunning ? (
              <Square className="w-4 h-4 fill-current" />
            ) : (
              <Play className="w-4 h-4 fill-current" />
            )}
            <span>{anyRunning ? "Stop All" : "Start All"}</span>
          </button>

          <button
            onClick={() => handleOpenUrl("http://localhost")}
            className="btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl bg-slate-800/75 hover:bg-sky-500/20 border border-slate-700/75 hover:border-sky-400/40 text-slate-200 hover:text-sky-200 text-[11px] font-medium shadow-[0_3px_0_#0b1120] active:shadow-none cursor-pointer"
          >
            <Globe className="w-4 h-4 text-sky-400" />
            <span>Web</span>
          </button>

          <button
            onClick={() => handleOpenUrl("http://localhost/phpmyadmin")}
            className="btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl bg-slate-800/75 hover:bg-amber-500/20 border border-slate-700/75 hover:border-amber-400/40 text-slate-200 hover:text-amber-200 text-[11px] font-medium shadow-[0_3px_0_#0b1120] active:shadow-none cursor-pointer"
          >
            <Database className="w-4 h-4 text-amber-400" />
            <span>Database</span>
          </button>

          <button
            onClick={() => handleOpenUrl("http://127.0.0.1:8025")}
            className="btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl bg-slate-800/75 hover:bg-fuchsia-500/20 border border-slate-700/75 hover:border-fuchsia-400/40 text-slate-200 hover:text-fuchsia-200 text-[11px] font-medium shadow-[0_3px_0_#0b1120] active:shadow-none cursor-pointer"
          >
            <Mail className="w-4 h-4 text-fuchsia-400" />
            <span>Mailpit</span>
          </button>

          <button
            onClick={handleOpenTerminal}
            className="btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl bg-slate-800/75 hover:bg-indigo-500/20 border border-slate-700/75 hover:border-indigo-400/40 text-slate-200 hover:text-indigo-200 text-[11px] font-medium shadow-[0_3px_0_#0b1120] active:shadow-none cursor-pointer"
          >
            <Terminal className="w-4 h-4 text-indigo-400" />
            <span>Terminal</span>
          </button>

          <button
            onClick={handleOpenWww}
            className="btn-tactile flex flex-col items-center justify-center gap-1 py-2 px-1 rounded-2xl bg-slate-800/75 hover:bg-teal-500/20 border border-slate-700/75 hover:border-teal-400/40 text-slate-200 hover:text-teal-200 text-[11px] font-medium shadow-[0_3px_0_#0b1120] active:shadow-none cursor-pointer"
          >
            <FolderOpen className="w-4 h-4 text-teal-400" />
            <span>Root</span>
          </button>
        </div>
      </section>

      {/* Collapsible Real-time Console / Log Drawer */}
      <footer className="border-t border-slate-800 bg-[#090d13]">
        <div
          onClick={() => setLogOpen((v) => !v)}
          className="px-4 py-1.5 flex items-center justify-between gap-2 cursor-pointer hover:bg-slate-800/40 transition-colors"
        >
          <div className="flex items-center gap-2 min-w-0 text-[11px]">
            <span className="font-semibold text-slate-300 shrink-0">Console</span>
            <span className="px-1.5 py-0.2 rounded-full bg-slate-800 text-slate-400 font-mono text-[10px] shrink-0">
              {logs.length}
            </span>
            {!logOpen && latestLog && (
              <span className="text-slate-500 truncate font-mono">
                [{latestLog.service}] {latestLog.message}
              </span>
            )}
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            {logOpen && logs.length > 0 && (
              <button
                onClick={(e) => {
                  e.stopPropagation();
                  void handleClearLogs();
                }}
                title="ล้าง Log"
                className="p-1 rounded-md text-slate-400 hover:text-rose-300 hover:bg-slate-800 cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            )}
            <span className="text-slate-400">
              {logOpen ? (
                <ChevronDown className="w-4 h-4" />
              ) : (
                <ChevronUp className="w-4 h-4" />
              )}
            </span>
          </div>
        </div>

        {logOpen && (
          <div className="h-36 overflow-y-auto himserv-scroll px-4 pb-2.5 pt-1 font-mono text-[11px] space-y-1 border-t border-slate-800/70 select-text">
            {logs.length === 0 ? (
              <div className="text-slate-600 italic py-4 text-center">
                ยังไม่มีข้อความ Log
              </div>
            ) : (
              logs.map((entry, idx) => {
                const levelColor =
                  entry.level === "error"
                    ? "text-rose-400"
                    : entry.level === "warn"
                    ? "text-amber-300"
                    : entry.level === "success"
                    ? "text-emerald-400"
                    : "text-slate-300";

                return (
                  <div key={`${entry.timestamp}-${idx}`} className="flex gap-2 leading-relaxed">
                    <span className="text-slate-600 shrink-0">{entry.timestamp}</span>
                    <span className="text-indigo-400 shrink-0">[{entry.service}]</span>
                    <span className={`${levelColor} break-all`}>{entry.message}</span>
                  </div>
                );
              })
            )}
            <div ref={logEndRef} />
          </div>
        )}
      </footer>
    </div>
  );
}
