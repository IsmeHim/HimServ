use std::fs;
use std::path::{Path, PathBuf};

/// Converts a Windows path to clean forward-slash notation suitable for Apache/MySQL configs.
pub fn to_forward_slashes(path: &Path) -> String {
    let raw = path.to_string_lossy().to_string();
    let trimmed = raw.strip_prefix(r"\\?\").unwrap_or(&raw);
    trimmed.replace('\\', "/")
}

/// Ensures the standard portable directory tree exists under `root`.
pub fn ensure_portable_directories(root: &Path) -> Result<Vec<String>, String> {
    let dirs = [
        "bin/apache",
        "bin/php",
        "bin/mysql",
        "bin/mailpit",
        "etc/apps/phpMyAdmin",
        "data/mysql",
        "www",
        "logs",
    ];

    let mut created = Vec::new();
    for rel in dirs {
        let full = root.join(rel);
        if !full.exists() {
            fs::create_dir_all(&full)
                .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ {}: {}", full.display(), e))?;
            created.push(rel.to_string());
        }
    }

    // Create a friendly starter welcome page if /www is empty
    let www_dir = root.join("www");
    let index_php = www_dir.join("index.php");
    let index_html = www_dir.join("index.html");
    if !index_php.exists() && !index_html.exists() {
        let welcome_php = r#"<?php
$phpVersion = phpversion();
?>
<!DOCTYPE html>
<html lang="th">
<head>
  <meta charset="UTF-8">
  <title>HimServ — Local Development Ready</title>
  <style>
    body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: #0d1117; color: #e6edf3; display: grid; place-items: center; min-height: 100vh; }
    .card { background: #161b22; border: 1px solid #30363d; border-radius: 16px; padding: 2rem 2.5rem; max-width: 480px; text-align: center; box-shadow: 0 20px 50px rgba(0,0,0,0.4); }
    h1 { margin: 0 0 0.5rem; font-size: 1.75rem; background: linear-gradient(90deg, #818cf8, #34d399); -webkit-background-clip: text; -webkit-text-fill-color: transparent; }
    p { color: #8b949e; line-height: 1.6; }
    .badge { display: inline-block; margin-top: 0.75rem; padding: 0.35rem 0.85rem; border-radius: 999px; background: rgba(52, 211, 153, 0.12); color: #34d399; font-family: monospace; font-size: 0.875rem; border: 1px solid rgba(52, 211, 153, 0.3); }
    .links { margin-top: 1.5rem; display: flex; gap: 0.75rem; justify-content: center; flex-wrap: wrap; }
    a { text-decoration: none; color: #c9d1d9; background: #21262d; border: 1px solid #30363d; padding: 0.5rem 1rem; border-radius: 10px; font-size: 0.875rem; }
    a:hover { border-color: #818cf8; color: #fff; }
  </style>
</head>
<body>
  <div class="card">
    <h1>HimServ พร้อมใช้งานแล้ว!</h1>
    <p>Apache + PHP ทำงานปกติ วางโปรเจกต์ของคุณไว้ในโฟลเดอร์ <code>/www</code> ได้เลย</p>
    <div class="badge">PHP <?= htmlspecialchars($phpVersion) ?></div>
    <div class="links">
      <a href="/phpmyadmin">phpMyAdmin</a>
      <a href="http://127.0.0.1:8025" target="_blank">Mailpit Inbox</a>
    </div>
  </div>
</body>
</html>
"#;
        let _ = fs::write(&index_php, welcome_php);
    }

    Ok(created)
}

/// Locates `httpd.exe` supporting both `/bin/apache/bin/httpd.exe`, `/bin/apache/httpd.exe`, and `/bin/apache/Apache24/bin/httpd.exe`.
pub fn find_httpd_exe(root: &Path) -> Option<PathBuf> {
    let candidates = [
        root.join("bin").join("apache").join("bin").join("httpd.exe"),
        root.join("bin").join("apache").join("httpd.exe"),
        root.join("bin").join("apache").join("Apache24").join("bin").join("httpd.exe"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Resolves Apache SRVROOT based on where `httpd.exe` lives.
pub fn resolve_apache_root(root: &Path) -> PathBuf {
    if let Some(httpd) = find_httpd_exe(root) {
        if let Some(parent) = httpd.parent() {
            if parent
                .file_name()
                .map(|n| n.eq_ignore_ascii_case("bin"))
                .unwrap_or(false)
            {
                if let Some(grandparent) = parent.parent() {
                    return grandparent.to_path_buf();
                }
            }
            return parent.to_path_buf();
        }
    }
    root.join("bin").join("apache")
}

/// Locates a MySQL binary (e.g., `mysqld.exe` or `mysqladmin.exe`).
pub fn find_mysql_exe(root: &Path, exe_name: &str) -> Option<PathBuf> {
    let candidates = [
        root.join("bin").join("mysql").join("bin").join(exe_name),
        root.join("bin").join("mysql").join(exe_name),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// Resolves MySQL basedir from `mysqld.exe` location.
pub fn resolve_mysql_base(root: &Path) -> PathBuf {
    if let Some(mysqld) = find_mysql_exe(root, "mysqld.exe") {
        if let Some(parent) = mysqld.parent() {
            if parent
                .file_name()
                .map(|n| n.eq_ignore_ascii_case("bin"))
                .unwrap_or(false)
            {
                if let Some(grandparent) = parent.parent() {
                    return grandparent.to_path_buf();
                }
            }
            return parent.to_path_buf();
        }
    }
    root.join("bin").join("mysql")
}

/// Locates `mailpit.exe` inside `/bin/mailpit/`.
pub fn find_mailpit_exe(root: &Path) -> Option<PathBuf> {
    let candidate = root.join("bin").join("mailpit").join("mailpit.exe");
    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

/// Locates `php8apache2_4.dll` inside `/bin/php/`.
pub fn find_php_apache_dll(root: &Path) -> Option<PathBuf> {
    let candidate = root.join("bin").join("php").join("php8apache2_4.dll");
    if candidate.is_file() {
        Some(candidate)
    } else {
        None
    }
}

/// Synchronizes `bin/php/php.ini` with the current portable `extension_dir` and required extensions.
pub fn sync_php_ini(root: &Path) -> Result<(), String> {
    let php_dir = root.join("bin").join("php");
    if !php_dir.is_dir() {
        return Ok(());
    }

    let ini_path = php_dir.join("php.ini");
    if !ini_path.is_file() {
        let dev_ini = php_dir.join("php.ini-development");
        let prod_ini = php_dir.join("php.ini-production");
        if dev_ini.is_file() {
            fs::copy(&dev_ini, &ini_path)
                .map_err(|e| format!("ไม่สามารถคัดลอก php.ini-development: {}", e))?;
        } else if prod_ini.is_file() {
            fs::copy(&prod_ini, &ini_path)
                .map_err(|e| format!("ไม่สามารถคัดลอก php.ini-production: {}", e))?;
        } else {
            return Ok(());
        }
    }

    let raw = fs::read_to_string(&ini_path)
        .map_err(|e| format!("ไม่สามารถอ่านไฟล์ php.ini: {}", e))?;
    // Strip UTF-8 BOM if present
    let content = raw.trim_start_matches('\u{feff}');
    let ext_dir_str = to_forward_slashes(&php_dir.join("ext"));
    let target_ext_line = format!("extension_dir = \"{}\"", ext_dir_str);

    let required_exts = [
        "curl",
        "exif",
        "fileinfo",
        "gd",
        "intl",
        "mbstring",
        "mysqli",
        "openssl",
        "pdo_mysql",
        "pdo_sqlite",
        "sqlite3",
        "zip",
    ];
    let mut updated_ext_dir = false;
    let mut out_lines: Vec<String> = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();

        // Update active or Windows-default extension_dir line to full portable path
        if trimmed == ";extension_dir = \"ext\""
            || (trimmed.starts_with("extension_dir") && trimmed.contains('='))
        {
            if !updated_ext_dir {
                out_lines.push(target_ext_line.clone());
                updated_ext_dir = true;
            }
            continue;
        }

        // Suppress PHP 8.6 deprecation banners in tools like phpMyAdmin
        if trimmed == "error_reporting = E_ALL" {
            out_lines.push("error_reporting = E_ALL & ~E_DEPRECATED".to_string());
            continue;
        }

        // Enable essential extensions for MySQL & phpMyAdmin
        let mut matched_ext = false;
        for ext in required_exts {
            if trimmed == format!(";extension={}", ext) {
                out_lines.push(format!("extension={}", ext));
                matched_ext = true;
                break;
            }
        }
        if matched_ext {
            continue;
        }

        out_lines.push(line.to_string());
    }

    if !updated_ext_dir {
        out_lines.push(target_ext_line);
    }

    fs::write(&ini_path, out_lines.join("\r\n"))
        .map_err(|e| format!("ไม่สามารถบันทึกไฟล์ php.ini: {}", e))?;

    Ok(())
}

/// Dynamically generates Apache's `httpd.conf` with portable paths, PHP module, and phpMyAdmin alias.
pub fn generate_apache_config(root: &Path) -> Result<PathBuf, String> {
    let _ = sync_php_ini(root);
    let apache_root = resolve_apache_root(root);
    let conf_dir = apache_root.join("conf");
    let logs_dir = root.join("logs");
    let www_dir = root.join("www");
    let php_dir = root.join("bin").join("php");
    let pma_dir = root.join("etc").join("apps").join("phpMyAdmin");

    fs::create_dir_all(&conf_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ conf ของ Apache: {}", e))?;
    fs::create_dir_all(&logs_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ logs: {}", e))?;
    fs::create_dir_all(&www_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ www: {}", e))?;

    let srvroot_str = to_forward_slashes(&apache_root);
    let www_str = to_forward_slashes(&www_dir);
    let logs_str = to_forward_slashes(&logs_dir);
    let php_str = to_forward_slashes(&php_dir);
    let pma_str = to_forward_slashes(&pma_dir);

    let modules_dir = apache_root.join("modules");
    let standard_modules = [
        ("access_compat_module", "mod_access_compat.so"),
        ("alias_module", "mod_alias.so"),
        ("authz_core_module", "mod_authz_core.so"),
        ("authz_host_module", "mod_authz_host.so"),
        ("autoindex_module", "mod_autoindex.so"),
        ("dir_module", "mod_dir.so"),
        ("env_module", "mod_env.so"),
        ("headers_module", "mod_headers.so"),
        ("log_config_module", "mod_log_config.so"),
        ("mime_module", "mod_mime.so"),
        ("negotiation_module", "mod_negotiation.so"),
        ("rewrite_module", "mod_rewrite.so"),
        ("setenvif_module", "mod_setenvif.so"),
    ];

    let mut module_lines = String::new();
    for (mod_name, mod_file) in standard_modules {
        // Include module if modules/ dir doesn't exist yet (default template) or if the .so file exists
        if !modules_dir.exists() || modules_dir.join(mod_file).is_file() {
            module_lines.push_str(&format!("LoadModule {} modules/{}\n", mod_name, mod_file));
        }
    }

    let php_section = if let Some(dll_path) = find_php_apache_dll(root) {
        let dll_str = to_forward_slashes(&dll_path);
        format!(
            r#"# PHP 8 Module (Auto-detected)
PHPIniDir "{php_str}"
LoadModule php_module "{dll_str}"
<IfModule php_module>
    AddType application/x-httpd-php .php
</IfModule>
"#,
            php_str = php_str,
            dll_str = dll_str
        )
    } else {
        format!(
            "# PHP 8 Module: ไม่พบ {}/php8apache2_4.dll (ข้ามการโหลด PHP)\n",
            php_str
        )
    };

    let mime_types_line = if conf_dir.join("mime.types").is_file() {
        "    TypesConfig conf/mime.types".to_string()
    } else {
        "    # mime.types not found; using basic AddType rules".to_string()
    };

    let conf_content = format!(
        r#"# =========================================================
# HimServ Auto-Generated Apache Configuration (Portable)
# =========================================================
Define SRVROOT "{srvroot_str}"
ServerRoot "${{SRVROOT}}"

Listen 80
ServerName localhost:80
PidFile "{logs_str}/httpd.pid"

{module_lines}
{php_section}
<IfModule mime_module>
{mime_types_line}
    AddType application/x-compress .Z
    AddType application/x-gzip .gz .tgz
    AddType text/html .shtml
</IfModule>

ServerAdmin admin@localhost

<Directory />
    AllowOverride none
    Require all denied
</Directory>

DocumentRoot "{www_str}"
<Directory "{www_str}">
    Options Indexes FollowSymLinks
    AllowOverride All
    Require all granted
</Directory>

<IfModule dir_module>
    DirectoryIndex index.php index.html index.htm
</IfModule>

<Files ".ht*">
    Require all denied
</Files>

ErrorLog "{logs_str}/apache_error.log"
LogLevel warn

<IfModule log_config_module>
    LogFormat "%h %l %u %t \"%r\" %>s %b" common
    CustomLog "{logs_str}/apache_access.log" common
</IfModule>

# phpMyAdmin Alias
Alias /phpmyadmin "{pma_str}"
<Directory "{pma_str}">
    Options Indexes FollowSymLinks
    AllowOverride All
    Require all granted
</Directory>
"#,
        srvroot_str = srvroot_str,
        logs_str = logs_str,
        module_lines = module_lines,
        php_section = php_section,
        mime_types_line = mime_types_line,
        www_str = www_str,
        pma_str = pma_str,
    );

    let conf_path = conf_dir.join("httpd.conf");
    fs::write(&conf_path, conf_content)
        .map_err(|e| format!("ไม่สามารถเขียนไฟล์ httpd.conf: {}", e))?;

    Ok(conf_path)
}

/// Dynamically generates MySQL's `my.ini` pointing to portable `basedir` and `/data/mysql`.
pub fn generate_mysql_config(root: &Path) -> Result<PathBuf, String> {
    let mysql_base = resolve_mysql_base(root);
    let data_dir = root.join("data").join("mysql");
    let logs_dir = root.join("logs");

    fs::create_dir_all(&mysql_base)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ MySQL: {}", e))?;
    fs::create_dir_all(&data_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ data/mysql: {}", e))?;
    fs::create_dir_all(&logs_dir)
        .map_err(|e| format!("ไม่สามารถสร้างโฟลเดอร์ logs: {}", e))?;

    let base_str = to_forward_slashes(&mysql_base);
    let data_str = to_forward_slashes(&data_dir);
    let logs_str = to_forward_slashes(&logs_dir);

    let ini_content = format!(
        r#"# =========================================================
# HimServ Auto-Generated MySQL Configuration (Portable)
# =========================================================
[mysqld]
basedir={base_str}
datadir={data_str}
port=3306
bind-address=127.0.0.1
character-set-server=utf8mb4
collation-server=utf8mb4_unicode_ci
max_allowed_packet=64M
log-error={logs_str}/mysql_error.log

[client]
port=3306
default-character-set=utf8mb4
"#,
        base_str = base_str,
        data_str = data_str,
        logs_str = logs_str
    );

    let ini_path = root.join("bin").join("mysql").join("my.ini");
    fs::write(&ini_path, ini_content)
        .map_err(|e| format!("ไม่สามารถเขียนไฟล์ my.ini: {}", e))?;

    Ok(ini_path)
}
