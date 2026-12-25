<?php
declare(strict_types=1);

// 1. Optional phpinfo() view
if (isset($_GET['phpinfo'])) {
    phpinfo();
    exit;
}

$wwwDir = __DIR__;
$configFile = $wwwDir . DIRECTORY_SEPARATOR . '.himserv-projects.json';

// Load saved custom project URLs
$customLinks = [];
if (is_file($configFile)) {
    $decoded = json_decode((string) file_get_contents($configFile), true);
    if (is_array($decoded)) {
        $customLinks = $decoded;
    }
}

// 2. Handle AJAX save / reset of custom project URLs
if ($_SERVER['REQUEST_METHOD'] === 'POST') {
    header('Content-Type: application/json; charset=utf-8');
    $payload = json_decode((string) file_get_contents('php://input'), true);
    if (!is_array($payload)) {
        http_response_code(400);
        echo json_encode(['ok' => false, 'error' => 'Invalid JSON payload']);
        exit;
    }

    $action = (string) ($payload['action'] ?? '');
    $folder = basename((string) ($payload['folder'] ?? ''));

    if ($folder === '' || $folder === '.' || $folder === '..' || !is_dir($wwwDir . DIRECTORY_SEPARATOR . $folder)) {
        http_response_code(400);
        echo json_encode(['ok' => false, 'error' => 'ไม่พบโฟลเดอร์โปรเจกต์']);
        exit;
    }

    if ($action === 'save') {
        $url = trim((string) ($payload['url'] ?? ''));
        if ($url === '') {
            unset($customLinks[$folder]);
        } else {
            // Normalize relative path if user didn't include http(s):// or leading /
            if (!preg_match('#^https?://#i', $url) && !str_starts_with($url, '/')) {
                $url = '/' . $url;
            }
            $customLinks[$folder] = $url;
        }
    } elseif ($action === 'reset') {
        unset($customLinks[$folder]);
    } else {
        http_response_code(400);
        echo json_encode(['ok' => false, 'error' => 'Unknown action']);
        exit;
    }

    $saved = file_put_contents(
        $configFile,
        json_encode($customLinks, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE)
    );

    if ($saved === false) {
        http_response_code(500);
        echo json_encode(['ok' => false, 'error' => 'ไม่สามารถบันทึกไฟล์ .himserv-projects.json ได้']);
        exit;
    }

    echo json_encode(['ok' => true]);
    exit;
}

// 3. Scan project folders inside /www
$scheme = (!empty($_SERVER['HTTPS']) && $_SERVER['HTTPS'] !== 'off') ? 'https' : 'http';
$host = $_SERVER['HTTP_HOST'] ?? 'localhost';
$baseOrigin = $scheme . '://' . $host;

$projects = [];
$entries = @scandir($wwwDir) ?: [];
foreach ($entries as $entry) {
    if ($entry === '.' || $entry === '..' || str_starts_with($entry, '.') || $entry === 'node_modules') {
        continue;
    }
    $fullPath = $wwwDir . DIRECTORY_SEPARATOR . $entry;
    if (!is_dir($fullPath)) {
        continue;
    }

    $hasPublicPhp = is_file($fullPath . DIRECTORY_SEPARATOR . 'public' . DIRECTORY_SEPARATOR . 'index.php');
    $hasPublicHtml = is_file($fullPath . DIRECTORY_SEPARATOR . 'public' . DIRECTORY_SEPARATOR . 'index.html');
    $hasArtisan = is_file($fullPath . DIRECTORY_SEPARATOR . 'artisan');
    $hasWp = is_file($fullPath . DIRECTORY_SEPARATOR . 'wp-login.php') || is_file($fullPath . DIRECTORY_SEPARATOR . 'wp-config.php');
    $hasComposer = is_file($fullPath . DIRECTORY_SEPARATOR . 'composer.json');
    $hasIndexPhp = is_file($fullPath . DIRECTORY_SEPARATOR . 'index.php');
    $hasIndexHtml = is_file($fullPath . DIRECTORY_SEPARATOR . 'index.html');

    // Auto-detect project type & default URL
    $encodedFolder = rawurlencode($entry);
    if ($hasArtisan && $hasPublicPhp) {
        $type = 'Laravel';
        $badgeClass = 'badge-laravel';
        $defaultUrl = '/' . $encodedFolder . '/public/';
    } elseif ($hasWp) {
        $type = 'WordPress';
        $badgeClass = 'badge-wp';
        $defaultUrl = '/' . $encodedFolder . '/';
    } elseif ($hasPublicPhp || $hasPublicHtml) {
        $type = 'PHP / Public';
        $badgeClass = 'badge-public';
        $defaultUrl = '/' . $encodedFolder . '/public/';
    } elseif ($hasIndexPhp || $hasComposer) {
        $type = 'PHP';
        $badgeClass = 'badge-php';
        $defaultUrl = '/' . $encodedFolder . '/';
    } elseif ($hasIndexHtml) {
        $type = 'HTML';
        $badgeClass = 'badge-html';
        $defaultUrl = '/' . $encodedFolder . '/';
    } else {
        $type = 'Folder';
        $badgeClass = 'badge-folder';
        $defaultUrl = '/' . $encodedFolder . '/';
    }

    $isCustom = isset($customLinks[$entry]) && is_string($customLinks[$entry]) && $customLinks[$entry] !== '';
    $activeUrl = $isCustom ? $customLinks[$entry] : $defaultUrl;
    $displayUrl = preg_match('#^https?://#i', $activeUrl) ? $activeUrl : ($baseOrigin . $activeUrl);

    $projects[] = [
        'name' => $entry,
        'type' => $type,
        'badgeClass' => $badgeClass,
        'defaultUrl' => $defaultUrl,
        'activeUrl' => $activeUrl,
        'displayUrl' => $displayUrl,
        'isCustom' => $isCustom,
        'mtime' => @filemtime($fullPath) ?: 0,
    ];
}

usort($projects, static fn(array $a, array $b): int => strcasecmp($a['name'], $b['name']));

$phpVersion = PHP_VERSION;
$serverSoftware = $_SERVER['SERVER_SOFTWARE'] ?? 'Apache';
$apacheShort = preg_match('#Apache/([0-9.]+)#i', $serverSoftware, $m) ? 'Apache ' . $m[1] : 'Apache';
?>
<!DOCTYPE html>
<html lang="th">
<head>
  <meta charset="UTF-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>HimServ — Localhost Dashboard</title>
  <style>
    :root {
      --bg: #080c14;
      --surface: #0e1420;
      --surface-hover: #131c2e;
      --border: rgba(148, 163, 184, 0.14);
      --border-strong: rgba(56, 189, 248, 0.35);
      --text: #f1f5f9;
      --muted: #94a3b8;
      --sky: #38bdf8;
      --orange: #fb923c;
      --emerald: #34d399;
      --rose: #fb7185;
    }

    * { box-sizing: border-box; }

    body {
      margin: 0;
      min-height: 100vh;
      background-color: var(--bg);
      background-image:
        radial-gradient(ellipse 60% 40% at 20% 0%, rgba(56, 189, 248, 0.14), transparent 65%),
        radial-gradient(ellipse 50% 35% at 85% 5%, rgba(251, 146, 60, 0.11), transparent 65%),
        linear-gradient(to right, rgba(148, 163, 184, 0.045) 1px, transparent 1px),
        linear-gradient(to bottom, rgba(148, 163, 184, 0.045) 1px, transparent 1px);
      background-size: 100% 100%, 100% 100%, 40px 40px, 40px 40px;
      color: var(--text);
      font-family: "Inter", "Segoe UI", system-ui, -apple-system, sans-serif;
      -webkit-font-smoothing: antialiased;
    }

    .container {
      max-width: 1080px;
      margin: 0 auto;
      padding: 2.25rem 1.25rem 4rem;
    }

    /* Header */
    .header {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 1rem;
      padding-bottom: 1.5rem;
      border-bottom: 1px solid var(--border);
    }

    .brand {
      display: flex;
      align-items: center;
      gap: 0.9rem;
    }

    .logo-box {
      width: 48px;
      height: 48px;
      border-radius: 14px;
      background: linear-gradient(135deg, #0ea5e9, #f97316);
      padding: 2px;
      box-shadow: 0 10px 30px rgba(14, 165, 233, 0.25);
      flex-shrink: 0;
    }

    .logo-inner {
      width: 100%;
      height: 100%;
      border-radius: 12px;
      background: #0b111d;
      display: grid;
      place-items: center;
      font-weight: 800;
      font-size: 1.35rem;
      background-image: linear-gradient(135deg, #38bdf8, #fb923c);
      -webkit-background-clip: text;
      -webkit-text-fill-color: transparent;
      background-color: #0b111d;
    }

    .brand-title {
      margin: 0;
      font-size: 1.5rem;
      font-weight: 800;
      letter-spacing: -0.02em;
      display: flex;
      align-items: center;
      gap: 0.55rem;
    }

    .brand-sub {
      margin: 0.2rem 0 0;
      font-size: 0.85rem;
      color: var(--muted);
    }

    .pill-live {
      display: inline-flex;
      align-items: center;
      gap: 0.35rem;
      font-size: 0.72rem;
      font-weight: 600;
      padding: 0.2rem 0.6rem;
      border-radius: 999px;
      background: rgba(52, 211, 153, 0.12);
      color: var(--emerald);
      border: 1px solid rgba(52, 211, 153, 0.3);
    }

    .dot {
      width: 7px;
      height: 7px;
      border-radius: 999px;
      background: var(--emerald);
      box-shadow: 0 0 8px var(--emerald);
    }

    /* Quick Tool Buttons */
    .quick-bar {
      display: flex;
      flex-wrap: wrap;
      gap: 0.55rem;
    }

    .tool-btn {
      display: inline-flex;
      align-items: center;
      gap: 0.45rem;
      padding: 0.55rem 0.95rem;
      border-radius: 12px;
      background: var(--surface);
      border: 1px solid var(--border);
      color: #e2e8f0;
      text-decoration: none;
      font-size: 0.82rem;
      font-weight: 600;
      transition: transform 130ms ease, border-color 150ms ease, background 150ms ease;
      box-shadow: 0 3px 0 rgba(2, 6, 23, 0.8);
    }

    .tool-btn:hover {
      background: var(--surface-hover);
      border-color: var(--border-strong);
      transform: translateY(-1px);
    }

    .tool-btn:active {
      transform: translateY(1px);
      box-shadow: none;
    }

    /* System Info + Search Row */
    .controls {
      margin-top: 1.5rem;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 0.9rem;
    }

    .stats {
      display: flex;
      flex-wrap: wrap;
      gap: 0.5rem;
    }

    .stat-chip {
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.78rem;
      padding: 0.35rem 0.75rem;
      border-radius: 10px;
      background: rgba(15, 23, 42, 0.85);
      border: 1px solid var(--border);
      color: #cbd5e1;
    }

    .stat-chip strong { color: var(--sky); }

    .search-wrap {
      position: relative;
      flex: 1 1 240px;
      max-width: 340px;
    }

    .search-input {
      width: 100%;
      padding: 0.6rem 0.9rem 0.6rem 2.3rem;
      border-radius: 12px;
      background: var(--surface);
      border: 1px solid var(--border);
      color: var(--text);
      font-size: 0.85rem;
      outline: none;
      transition: border-color 150ms ease, box-shadow 150ms ease;
    }

    .search-input:focus {
      border-color: var(--sky);
      box-shadow: 0 0 0 3px rgba(56, 189, 248, 0.14);
    }

    .search-icon {
      position: absolute;
      left: 0.75rem;
      top: 50%;
      transform: translateY(-50%);
      color: var(--muted);
      pointer-events: none;
    }

    /* Section Title */
    .section-head {
      margin: 1.75rem 0 0.9rem;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 0.75rem;
    }

    .section-title {
      margin: 0;
      font-size: 0.95rem;
      font-weight: 700;
      color: #e2e8f0;
      letter-spacing: 0.01em;
    }

    .section-hint {
      font-size: 0.78rem;
      color: var(--muted);
    }

    /* Project Cards Grid */
    .grid {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
      gap: 1rem;
    }

    .card {
      position: relative;
      background: linear-gradient(180deg, rgba(17, 24, 39, 0.92), rgba(12, 17, 27, 0.96));
      border: 1px solid var(--border);
      border-radius: 18px;
      padding: 1.15rem;
      display: flex;
      flex-direction: column;
      justify-content: space-between;
      gap: 0.9rem;
      transition: transform 160ms ease, border-color 180ms ease, box-shadow 180ms ease;
    }

    .card:hover {
      transform: translateY(-3px);
      border-color: rgba(56, 189, 248, 0.4);
      box-shadow: 0 18px 40px rgba(0, 0, 0, 0.45);
    }

    .card-top {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 0.6rem;
    }

    .project-name {
      margin: 0;
      font-size: 1.05rem;
      font-weight: 700;
      color: #fff;
      word-break: break-word;
    }

    .badges {
      display: flex;
      align-items: center;
      gap: 0.35rem;
      flex-shrink: 0;
    }

    .badge {
      font-size: 0.68rem;
      font-weight: 700;
      padding: 0.2rem 0.55rem;
      border-radius: 999px;
      border: 1px solid transparent;
      white-space: nowrap;
    }

    .badge-laravel { background: rgba(244, 63, 94, 0.14); color: #fda4af; border-color: rgba(244, 63, 94, 0.3); }
    .badge-wp { background: rgba(56, 189, 248, 0.14); color: #7dd3fc; border-color: rgba(56, 189, 248, 0.3); }
    .badge-public { background: rgba(251, 146, 60, 0.14); color: #fdba74; border-color: rgba(251, 146, 60, 0.3); }
    .badge-php { background: rgba(129, 140, 248, 0.15); color: #c7d2fe; border-color: rgba(129, 140, 248, 0.3); }
    .badge-html { background: rgba(52, 211, 153, 0.14); color: #6ee7b7; border-color: rgba(52, 211, 153, 0.3); }
    .badge-folder { background: rgba(148, 163, 184, 0.14); color: #cbd5e1; border-color: rgba(148, 163, 184, 0.25); }
    .badge-custom { background: rgba(250, 204, 21, 0.12); color: #fde047; border-color: rgba(250, 204, 21, 0.3); }

    .url-preview {
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.76rem;
      color: #93c5fd;
      background: rgba(8, 12, 20, 0.8);
      border: 1px solid rgba(148, 163, 184, 0.12);
      border-radius: 10px;
      padding: 0.45rem 0.65rem;
      overflow: hidden;
      text-overflow: ellipsis;
      white-space: nowrap;
    }

    .card-actions {
      display: flex;
      align-items: center;
      gap: 0.5rem;
    }

    .btn-open {
      flex: 1;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 0.4rem;
      padding: 0.55rem 0.85rem;
      border-radius: 12px;
      text-decoration: none;
      font-size: 0.82rem;
      font-weight: 700;
      color: #052e16;
      background: linear-gradient(180deg, #34d399, #10b981);
      box-shadow: 0 3px 0 #065f46;
      transition: transform 120ms ease, filter 120ms ease;
    }

    .btn-open:hover { filter: brightness(1.06); }
    .btn-open:active { transform: translateY(2px); box-shadow: none; }

    .btn-edit {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 0.35rem;
      padding: 0.55rem 0.8rem;
      border-radius: 12px;
      background: #161f30;
      border: 1px solid var(--border);
      color: #cbd5e1;
      font-size: 0.8rem;
      font-weight: 600;
      cursor: pointer;
      box-shadow: 0 3px 0 rgba(2, 6, 23, 0.8);
      transition: transform 120ms ease, border-color 140ms ease, color 140ms ease;
    }

    .btn-edit:hover {
      border-color: var(--sky);
      color: #fff;
    }
    .btn-edit:active { transform: translateY(2px); box-shadow: none; }

    /* Empty State */
    .empty {
      text-align: center;
      padding: 3rem 1.5rem;
      border-radius: 20px;
      background: var(--surface);
      border: 1px dashed rgba(148, 163, 184, 0.25);
      color: var(--muted);
    }

    .empty code {
      color: var(--sky);
      background: rgba(56, 189, 248, 0.1);
      padding: 0.15rem 0.45rem;
      border-radius: 6px;
    }

    /* Edit Modal */
    .modal-backdrop {
      position: fixed;
      inset: 0;
      background: rgba(2, 6, 23, 0.76);
      backdrop-filter: blur(6px);
      display: none;
      align-items: center;
      justify-content: center;
      padding: 1rem;
      z-index: 100;
    }

    .modal-backdrop.open { display: flex; }

    .modal {
      width: 100%;
      max-width: 460px;
      background: #0f1624;
      border: 1px solid rgba(148, 163, 184, 0.22);
      border-radius: 20px;
      padding: 1.4rem;
      box-shadow: 0 28px 80px rgba(0, 0, 0, 0.65);
    }

    .modal h3 {
      margin: 0 0 0.35rem;
      font-size: 1.05rem;
      color: #fff;
    }

    .modal p {
      margin: 0 0 1rem;
      font-size: 0.82rem;
      color: var(--muted);
      line-height: 1.5;
    }

    .field-label {
      display: block;
      font-size: 0.78rem;
      font-weight: 600;
      color: #cbd5e1;
      margin-bottom: 0.4rem;
    }

    .field-input {
      width: 100%;
      padding: 0.65rem 0.85rem;
      border-radius: 12px;
      background: #080c14;
      border: 1px solid rgba(148, 163, 184, 0.22);
      color: #fff;
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.84rem;
      outline: none;
    }

    .field-input:focus {
      border-color: var(--sky);
      box-shadow: 0 0 0 3px rgba(56, 189, 248, 0.15);
    }

    .quick-presets {
      margin-top: 0.65rem;
      display: flex;
      flex-wrap: wrap;
      gap: 0.4rem;
    }

    .preset-chip {
      font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace;
      font-size: 0.72rem;
      padding: 0.25rem 0.55rem;
      border-radius: 8px;
      background: #162033;
      border: 1px solid var(--border);
      color: #93c5fd;
      cursor: pointer;
    }

    .preset-chip:hover { border-color: var(--sky); color: #fff; }

    .modal-footer {
      margin-top: 1.25rem;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 0.5rem;
    }

    .modal-right {
      display: flex;
      gap: 0.5rem;
    }

    .btn-save {
      padding: 0.55rem 1.1rem;
      border-radius: 12px;
      border: none;
      background: linear-gradient(180deg, #38bdf8, #0284c7);
      color: #082f49;
      font-weight: 700;
      font-size: 0.82rem;
      cursor: pointer;
      box-shadow: 0 3px 0 #075985;
    }

    .btn-save:active { transform: translateY(2px); box-shadow: none; }

    .btn-ghost {
      padding: 0.55rem 0.9rem;
      border-radius: 12px;
      border: 1px solid var(--border);
      background: transparent;
      color: #cbd5e1;
      font-weight: 600;
      font-size: 0.8rem;
      cursor: pointer;
    }

    .btn-ghost:hover { background: rgba(148, 163, 184, 0.08); color: #fff; }

    .btn-reset {
      color: var(--orange);
      border-color: rgba(251, 146, 60, 0.3);
    }

    .footer {
      margin-top: 3rem;
      text-align: center;
      font-size: 0.76rem;
      color: #64748b;
    }
  </style>
</head>
<body>
  <div class="container">
    <header class="header">
      <div class="brand">
        <div class="logo-box">
          <div class="logo-inner">H</div>
        </div>
        <div>
          <h1 class="brand-title">
            HimServ
            <span class="pill-live"><span class="dot"></span> Localhost Ready</span>
          </h1>
          <p class="brand-sub">ศูนย์รวมโปรเจกต์ทั้งหมดในโฟลเดอร์ <code>/www</code> ของคุณ</p>
        </div>
      </div>

      <nav class="quick-bar">
        <a class="tool-btn" href="/phpmyadmin" target="_blank">
          <span>🗄️</span> phpMyAdmin
        </a>
        <a class="tool-btn" href="http://127.0.0.1:8025" target="_blank">
          <span>✉️</span> Mailpit (8025)
        </a>
        <a class="tool-btn" href="?phpinfo=1" target="_blank">
          <span>🐘</span> phpinfo()
        </a>
      </nav>
    </header>

    <div class="controls">
      <div class="stats">
        <span class="stat-chip">PHP <strong><?= htmlspecialchars($phpVersion) ?></strong></span>
        <span class="stat-chip"><strong><?= htmlspecialchars($apacheShort) ?></strong></span>
        <span class="stat-chip">โปรเจกต์ทั้งหมด: <strong><?= count($projects) ?></strong></span>
      </div>

      <div class="search-wrap">
        <svg class="search-icon" width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="11" cy="11" r="8"></circle>
          <path d="m21 21-4.3-4.3"></path>
        </svg>
        <input id="searchInput" class="search-input" type="search" placeholder="ค้นหาชื่อโปรเจกต์ใน /www..." autocomplete="off" />
      </div>
    </div>

    <div class="section-head">
      <h2 class="section-title">โปรเจกต์ของคุณ (/www)</h2>
      <span class="section-hint">ตรวจจับโฟลเดอร์ /public/ อัตโนมัติ · กดปุ่ม ✏️ เพื่อแก้ไขลิงก์เองได้</span>
    </div>

    <?php if (count($projects) === 0): ?>
      <div class="empty">
        <p style="font-size: 1rem; color: #e2e8f0; margin-bottom: 0.4rem;">ยังไม่มีโฟลเดอร์โปรเจกต์ใน <code>/www</code></p>
        <p style="margin: 0; font-size: 0.84rem;">วางโฟลเดอร์โปรเจกต์ PHP / Laravel / HTML ของคุณลงใน <code>/www</code> แล้วรีเฟรชหน้านี้ได้เลย!</p>
      </div>
    <?php else: ?>
      <div id="projectGrid" class="grid">
        <?php foreach ($projects as $p): ?>
          <article class="card" data-name="<?= htmlspecialchars(strtolower($p['name'])) ?>">
            <div class="card-top">
              <h3 class="project-name"><?= htmlspecialchars($p['name']) ?></h3>
              <div class="badges">
                <?php if ($p['isCustom']): ?>
                  <span class="badge badge-custom" title="ลิงก์ที่กำหนดเอง">Custom</span>
                <?php endif; ?>
                <span class="badge <?= htmlspecialchars($p['badgeClass']) ?>"><?= htmlspecialchars($p['type']) ?></span>
              </div>
            </div>

            <div class="url-preview" title="<?= htmlspecialchars($p['displayUrl']) ?>">
              <?= htmlspecialchars($p['displayUrl']) ?>
            </div>

            <div class="card-actions">
              <a class="btn-open" href="<?= htmlspecialchars($p['activeUrl']) ?>" target="_blank" rel="noopener">
                เปิดเว็บ ↗
              </a>
              <button
                type="button"
                class="btn-edit"
                onclick='openEditModal(<?= json_encode($p["name"]) ?>, <?= json_encode($p["activeUrl"]) ?>, <?= json_encode($p["defaultUrl"]) ?>)'
                title="แก้ไขลิงก์ทางลัดของโปรเจกต์นี้"
              >
                ✏️ แก้ไขลิงก์
              </button>
            </div>
          </article>
        <?php endforeach; ?>
      </div>
    <?php endif; ?>

    <footer class="footer">
      Powered by HimServ Portable Control Panel · DocumentRoot: <?= htmlspecialchars($wwwDir) ?>
    </footer>
  </div>

  <!-- Edit Custom URL Modal -->
  <div id="editModal" class="modal-backdrop" onclick="if (event.target === this) closeEditModal()">
    <div class="modal">
      <h3>แก้ไขลิงก์ทางลัด: <span id="modalProjectName" style="color: var(--sky);"></span></h3>
      <p>ใส่ Path เช่น <code>/project/public/</code> หรือ URL เต็มเช่น <code>http://localhost:5173</code> (บันทึกไว้ใน <code>.himserv-projects.json</code>)</p>

      <label class="field-label" for="modalUrlInput">ลิงก์ปลายทาง (Path หรือ URL)</label>
      <input id="modalUrlInput" class="field-input" type="text" placeholder="/my-project/public/" />

      <div class="quick-presets" id="modalPresets"></div>

      <div class="modal-footer">
        <button type="button" class="btn-ghost btn-reset" onclick="resetProjectUrl()">รีเซ็ตค่าเริ่มต้น</button>
        <div class="modal-right">
          <button type="button" class="btn-ghost" onclick="closeEditModal()">ยกเลิก</button>
          <button type="button" class="btn-save" onclick="saveProjectUrl()">บันทึกลิงก์</button>
        </div>
      </div>
    </div>
  </div>

  <script>
    const searchInput = document.getElementById('searchInput');
    const cards = Array.from(document.querySelectorAll('#projectGrid .card'));

    if (searchInput) {
      searchInput.addEventListener('input', () => {
        const q = searchInput.value.trim().toLowerCase();
        cards.forEach((card) => {
          const name = card.dataset.name || '';
          card.style.display = name.includes(q) ? '' : 'none';
        });
      });
    }

    let editingFolder = '';
    let editingDefaultUrl = '';

    function openEditModal(folder, currentUrl, defaultUrl) {
      editingFolder = folder;
      editingDefaultUrl = defaultUrl;
      document.getElementById('modalProjectName').textContent = folder;
      const input = document.getElementById('modalUrlInput');
      input.value = currentUrl;

      const enc = encodeURIComponent(folder);
      const presets = [
        '/' + enc + '/',
        '/' + enc + '/public/',
        '/' + enc + '/public/index.php',
      ];
      const presetsWrap = document.getElementById('modalPresets');
      presetsWrap.innerHTML = '';
      presets.forEach((p) => {
        const btn = document.createElement('button');
        btn.type = 'button';
        btn.className = 'preset-chip';
        btn.textContent = p;
        btn.onclick = () => { input.value = p; };
        presetsWrap.appendChild(btn);
      });

      document.getElementById('editModal').classList.add('open');
      setTimeout(() => input.focus(), 50);
    }

    function closeEditModal() {
      document.getElementById('editModal').classList.remove('open');
    }

    async function saveProjectUrl() {
      const url = document.getElementById('modalUrlInput').value.trim();
      const res = await fetch(window.location.pathname, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action: 'save', folder: editingFolder, url }),
      });
      if (res.ok) {
        window.location.reload();
      } else {
        alert('ไม่สามารถบันทึกลิงก์ได้');
      }
    }

    async function resetProjectUrl() {
      const res = await fetch(window.location.pathname, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ action: 'reset', folder: editingFolder }),
      });
      if (res.ok) {
        window.location.reload();
      } else {
        alert('ไม่สามารถรีเซ็ตลิงก์ได้');
      }
    }

    document.addEventListener('keydown', (e) => {
      if (e.key === 'Escape') closeEditModal();
      if (e.key === 'Enter' && document.getElementById('editModal').classList.contains('open')) {
        saveProjectUrl();
      }
    });
  </script>
</body>
</html>
