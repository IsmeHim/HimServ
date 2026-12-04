# HimServ — Portable Local Web Development Control Panel

**HimServ** คือแอปพลิเคชัน Desktop สำหรับ Windows ที่ช่วยจำลองสภาพแวดล้อมการพัฒนาเว็บ (Local Web Development Control Panel สไตล์ Laragon) ที่ทำงานเร็ว น้ำหนักเบา ย้ายโฟลเดอร์ได้อิสระ (Portable) และมีหน้าตาโทนมืด (Dark Mode) ที่สะอาดตา

สร้างด้วย **Rust + Tauri v2** (Backend) และ **React 19 + TypeScript + Vite + Tailwind CSS v4** (Frontend)

---

## ฟีเจอร์หลัก

- **Portable Architecture:** ย้ายโฟลเดอร์โปรแกรมไปไว้ที่ไดรฟ์ไหนก็ได้ โปรแกรมจะสร้างและอัปเดตไฟล์ `httpd.conf` และ `my.ini` ให้อัตโนมัติตามตำแหน่งโฟลเดอร์ปัจจุบัน
- **Background Process Management:** รัน Apache, MySQL และ Mailpit แบบเบื้องหลังโดยไม่มีหน้าต่างจอดำ (CMD) เด้งขึ้นมา (`CREATE_NO_WINDOW`)
- **MySQL Auto-Initialize & Graceful Shutdown:**
  - หาก `/data/mysql` ว่างเปล่า จะรัน `mysqld.exe --initialize-insecure` ให้อัตโนมัติในครั้งแรก (เข้าใช้งาน `root` โดยไม่ต้องใส่รหัสผ่าน)
  - สั่งปิด MySQL อย่างปลอดภัยด้วย `mysqladmin.exe -u root shutdown` และปิด Child Process ทั้งหมดอัตโนมัติเมื่อปิดหน้าต่างโปรแกรม
- **Port Availability Checker:** ตรวจสอบพอร์ต `80`, `3306`, `1025`, `8025` ก่อนเริ่มทำงาน พร้อมแจ้งเตือนทันทีหากพอร์ตไม่ว่าง
- **Quick Actions & Dev Terminal:** ปุ่มลัดเปิด `http://localhost`, `http://localhost/phpmyadmin`, `http://127.0.0.1:8025`, โฟลเดอร์ `/www` และเปิด Windows Terminal/PowerShell ที่เพิ่ม `PATH` ของ PHP, MySQL, Mailpit ให้อัตโนมัติ
- **Real-time Console Drawer:** ดู Log และ Error จากแต่ละ Service แบบเรียลไทม์

---

## โครงสร้างโฟลเดอร์แบบพกพา (Portable Directory Structure)

วางโฟลเดอร์เหล่านี้ไว้ที่ตำแหน่งเดียวกับ `HimServ.exe` (หรือโฟลเดอร์หลักที่คุณเลือกจากปุ่ม Root Path ในโปรแกรม):

```text
HimServ/
├── bin/
│   ├── apache/            # ไฟล์จาก Apache Lounge (เช่น bin/httpd.exe, modules/, conf/)
│   ├── php/               # ไฟล์จาก PHP Thread Safe (php-cgi.exe, php8apache2_4.dll, php.ini)
│   ├── mysql/             # ไฟล์จาก MySQL Community ZIP (bin/mysqld.exe, bin/mysqladmin.exe, my.ini)
│   └── mailpit/           # ไฟล์ mailpit.exe
├── etc/
│   └── apps/
│       └── phpMyAdmin/    # ไฟล์เว็บทั้งหมดของ phpMyAdmin (index.php อยู่ในโฟลเดอร์นี้)
├── data/
│   └── mysql/             # โฟลเดอร์เก็บข้อมูลฐานข้อมูล MySQL (ปล่อยว่างไว้สำหรับการรันครั้งแรก)
├── www/                   # โฟลเดอร์หลักสำหรับเก็บโปรเจกต์เว็บไซต์ของคุณ
└── logs/                  # ไฟล์ Log ของ Apache และ MySQL (สร้างให้อัตโนมัติ)
```

---

## ลิงก์ดาวน์โหลดและวิธีติดตั้งไฟล์ `.zip` ทั้ง 5 ตัว

### 1. Apache (Apache Lounge — Win64)
- **ดาวน์โหลด:** https://www.apachelounge.com/download/
- **ไฟล์ที่เลือก:** `httpd-2.4.xx-xxxxxx-Win64-VS17.zip` (แนะนำติดตั้ง Microsoft Visual C++ Redistributable x64 ด้วยหากยังไม่มี)
- **วิธีวางไฟล์:**
  1. แตกไฟล์ `.zip` จะพบโฟลเดอร์ `Apache24`
  2. คัดลอก **ไฟล์และโฟลเดอร์ทั้งหมดข้างใน `Apache24`** (`bin/`, `conf/`, `modules/` ฯลฯ) มาวางไว้ที่ `bin/apache/`
  3. ตรวจสอบให้มีไฟล์ `bin/apache/bin/httpd.exe` *(หมายเหตุ: HimServ รองรับทั้ง `bin/apache/bin/httpd.exe` และ `bin/apache/httpd.exe`)*

### 2. PHP (Windows Thread Safe — x64)
- **ดาวน์โหลด:** https://windows.php.net/download/
- **ไฟล์ที่เลือก:** PHP 8.x **VS16/VS17 x64 Thread Safe (ZIP)** *(สำคัญ: ต้องเป็นเวอร์ชัน **Thread Safe** เท่านั้น เพื่อให้มีไฟล์ `php8apache2_4.dll`)*
- **วิธีวางไฟล์:**
  1. แตกไฟล์ `.zip` ทั้งหมดมาวางไว้ที่ `bin/php/`
  2. ตรวจสอบให้มีไฟล์ `bin/php/php-cgi.exe` และ `bin/php/php8apache2_4.dll`
  3. คัดลอกไฟล์ `php.ini-development` แล้วเปลี่ยนชื่อเป็น `php.ini`
  4. เปิด `bin/php/php.ini` และเอาเครื่องหมาย `;` หน้าบรรทัดเหล่านี้ออกเพื่อให้ใช้กับ MySQL และ phpMyAdmin ได้สมบูรณ์:
     ```ini
     extension_dir = "ext"
     extension=curl
     extension=mbstring
     extension=mysqli
     extension=openssl
     extension=pdo_mysql
     ```

### 3. MySQL Community Server (ZIP Archive)
- **ดาวน์โหลด:** https://dev.mysql.com/downloads/mysql/
- **ไฟล์ที่เลือก:** Select Operating System: **Microsoft Windows** → ดาวน์โหลด **Windows (x86, 64-bit), ZIP Archive**
- **วิธีวางไฟล์:**
  1. แตกไฟล์ `.zip` จะได้โฟลเดอร์ `mysql-8.x.xx-winx64`
  2. คัดลอก **ไฟล์และโฟลเดอร์ทั้งหมดข้างใน** (`bin/`, `lib/`, `share/` ฯลฯ) มาวางไว้ที่ `bin/mysql/`
  3. ตรวจสอบให้มีไฟล์ `bin/mysql/bin/mysqld.exe` และ `bin/mysql/bin/mysqladmin.exe`
  4. ปล่อยโฟลเดอร์ `data/mysql/` ให้ว่างไว้ เมื่อกด **Start MySQL** ครั้งแรก HimServ จะสร้างฐานข้อมูลเริ่มต้นให้เองอัตโนมัติ (Username: `root`, Password: *ว่าง*)

### 4. phpMyAdmin
- **ดาวน์โหลด:** https://www.phpmyadmin.net/downloads/
- **ไฟล์ที่เลือก:** `phpMyAdmin-5.x.x-all-languages.zip`
- **วิธีวางไฟล์:**
  1. แตกไฟล์ `.zip` และคัดลอกไฟล์ทั้งหมดข้างในมาวางไว้ที่ `etc/apps/phpMyAdmin/` (ให้มีไฟล์ `etc/apps/phpMyAdmin/index.php`)
  2. *(แนะนำ)* คัดลอก `config.sample.inc.php` เป็น `config.inc.php` แล้วตั้งค่าดังนี้เพื่อให้ล็อกอิน `root` แบบไม่ใส่รหัสผ่านได้ทันที:
     ```php
     $cfg['blowfish_secret'] = 'himserv_local_dev_secret_key_32chars_min';
     $cfg['Servers'][$i]['AllowNoPassword'] = true;
     ```
  3. เข้าใช้งานได้ทันทีที่ `http://localhost/phpmyadmin`

### 5. Mailpit (Local Email Testing)
- **ดาวน์โหลด:** https://github.com/axllent/mailpit/releases/latest
- **ไฟล์ที่เลือก:** `mailpit-windows-amd64.zip`
- **วิธีวางไฟล์:**
  1. แตกไฟล์ `.zip` แล้วนำไฟล์ `mailpit.exe` มาวางไว้ที่ `bin/mailpit/mailpit.exe`
  2. เมื่อกด Start Mailpit ระบบจะรัน:
     - **SMTP Server:** `127.0.0.1:1025` (นำไปตั้งค่าใน `.env` ของ Laravel / Symfony / PHPMailer)
     - **Web UI (Inbox):** `http://127.0.0.1:8025`

---

## การพัฒนาและ Build โปรแกรม

### สิ่งที่ต้องมีในเครื่องพัฒนา (Prerequisites)
1. **Node.js** v20+ (`npm`)
2. **Rust Toolchain** ล่าสุด (ติดตั้งผ่าน https://rustup.rs/)
3. **Visual Studio C++ Build Tools** (Desktop development with C++) และ **WebView2** (มีมาให้แล้วบน Windows 10/11)

### คำสั่งใช้งาน

```powershell
# 1. ติดตั้ง Dependencies ฝั่ง Frontend
npm install

# 2. รันโหมดพัฒนา (Dev Mode)
npm run tauri dev

# 3. Build เป็นไฟล์ติดตั้ง / Portable EXE สำหรับ Windows
npm run tauri build
```

ไฟล์ `.exe` ที่ Build เสร็จแล้วจะอยู่ที่ `src-tauri/target/release/himserv.exe` สามารถนำไปวางคู่กับโฟลเดอร์ `bin/`, `etc/`, `data/`, `www/` เพื่อใช้งานแบบพกพาได้ทันที
