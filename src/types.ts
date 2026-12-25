export type ServiceId = "apache" | "mysql" | "mailpit";

export interface ServiceStatusInfo {
  id: ServiceId;
  name: string;
  running: boolean;
  pid: number | null;
  ports: number[];
  binary_found: boolean;
  binary_path: string;
}

export interface SystemSnapshot {
  app_version: string;
  php_version: string | null;
  root_path: string;
  services: ServiceStatusInfo[];
  all_running: boolean;
  any_running: boolean;
}

export interface UpdateInfo {
  latestVersion: string;
  downloadUrl: string;
}

export interface LogEntry {
  timestamp: string;
  level: "info" | "success" | "warn" | "error" | string;
  service: string;
  message: string;
}

export interface PortCheckResult {
  port: number;
  service: string;
  available: boolean;
  message: string;
}
