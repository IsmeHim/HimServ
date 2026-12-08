# HimServ — Portable Local Web Development Control Panel

**HimServ** คือโปรแกรมจำลองสภาพแวดล้อมการพัฒนาเว็บ (Local Web Development Control Panel สไตล์ Laragon) สำหรับ Windows ที่ทำงานเร็ว น้ำหนักเบา พกพาได้ (Portable) และมีหน้าตาโทนมืด (Dark Mode) ที่สะอาดตา

มาพร้อมชุดเครื่องมือครบในตัว: **Apache + PHP 8 + MySQL + phpMyAdmin + Mailpit**

[![Download Latest Release](https://img.shields.io/badge/Download-HimServ_Portable_(Windows_x64)-10b981?style=for-the-badge&logo=windows)](https://github.com/IsmeHim/HimServ/releases/latest)

---

## ดาวน์โหลดและเริ่มใช้งานใน 3 ขั้นตอน (สำหรับผู้ใช้ทั่วไป)

ไม่ต้องติดตั้งโปรแกรมลง Windows และไม่ต้องตั้งค่า Path เอง:

1. **ดาวน์โหลดไฟล์พร้อมใช้งาน (All-in-One ZIP):**
   กดที่ปุ่มสีเขียวด้านบน หรือเข้าไปที่หน้า [**GitHub Releases ล่าสุด**](https://github.com/IsmeHim/HimServ/releases/latest) แล้วดาวน์โหลดไฟล์ `HimServ-vX.X.X-Portable-Win64.zip`
2. **แตกไฟล์ (Extract):**
   แตกไฟล์ไปวางไว้ที่โฟลเดอร์ที่ต้องการ เช่น `C:\HimServ\` หรือ `D:\Tools\HimServ\` *(แนะนำไม่ให้มีเว้นวรรคหรือภาษาไทยในชื่อโฟลเดอร์)*
3. **เปิดใช้งานทันที:**
   ดับเบิลคลิกไฟล์ **`himserv.exe`** แล้วกดปุ่ม **"Start All"** สีเขียวมุมขวาบนได้เลย!
   > **Tip:** หากต้องการไอคอนไว้บนหน้าจอ Desktop ให้เก็บไฟล์ `himserv.exe` ไว้ในโฟลเดอร์หลัก (เช่น `C:\HimServ\`) แล้ว **คลิกขวา → Send to → Desktop (create shortcut)** หรือ **Pin to Taskbar** แทนการย้ายไฟล์ `.exe` ตัวจริงออกมาวางบน Desktop ครับ

---

## คู่มือการใช้งาน HimServ

### 1. วางโปรเจกต์เว็บไซต์ (`/www`)
- กดปุ่ม **Root** ที่แถบด้านล่างเพื่อเปิดโฟลเดอร์ `www/`
- วางโฟลเดอร์โปรเจกต์ของคุณไว้ข้างใน เช่น `www/my-shop/`
- กดปุ่ม **Web** หรือเปิดเบราว์เซอร์ไปที่ `http://localhost/my-shop`

### 2. การใช้งานฐานข้อมูล MySQL และ phpMyAdmin
- เมื่อกด Start MySQL **ครั้งแรก** โปรแกรมจะสร้างฐานข้อมูลเริ่มต้นใน `data/mysql/` ให้อัตโนมัติ (รอประมาณ 3–5 วินาที)
- ข้อมูลการเชื่อมต่อฐานข้อมูลเริ่มต้น:
  - **Host:** `127.0.0.1` หรือ `localhost`
  - **Port:** `3306`
  - **Username:** `root`
  - **Password:** *(ปล่อยว่าง)*
- กดปุ่ม **Database** ด้านล่างเพื่อเปิดหน้าจัดการฐานข้อมูล **phpMyAdmin** (`http://localhost/phpmyadmin`) ได้ทันที

### 3. ทดสอบรับ-ส่งอีเมลด้วย Mailpit (ไม่ต้องใช้อีเมลจริง)
เมื่อเปิด **Mailpit** ระบบจะดักจับอีเมลทั้งหมดที่ส่งออกจากโปรเจกต์ของคุณมาแสดงในกล่องจดหมายจำลอง:
- **หน้าดูอีเมล (Web UI):** กดปุ่ม **Mailpit** ด้านล่าง หรือเปิด `http://127.0.0.1:8025`
- **ตัวอย่างการตั้งค่าใน Laravel (`.env`):**
  ```env
  MAIL_MAILER=smtp
  MAIL_HOST=127.0.0.1
  MAIL_PORT=1025
  MAIL_USERNAME=null
  MAIL_PASSWORD=null
  MAIL_ENCRYPTION=null
  ```

### 4. การใช้ Dev Terminal (พร้อมคำสั่ง `php` และ `mysql`)
- กดปุ่ม **Terminal** ที่แถบด้านล่าง โปรแกรมจะเปิด Windows Terminal (หรือ PowerShell) ที่โฟลเดอร์ `www/` พร้อมเพิ่ม `PATH` ของ PHP, MySQL และ Mailpit ให้เฉพาะหน้าต่างนั้นทันที
- สามารถพิมพ์คำสั่ง `php -v`, `php artisan serve` หรือ `mysql -u root` ได้เลยโดยไม่ต้องตั้งค่า Environment Variable ของ Windows

### 5. การแก้ปัญหาเบื้องต้น (Troubleshooting)
- **แจ้งเตือน "พอร์ต 80 หรือ 3306 ไม่ว่าง":** แสดงว่ามีโปรแกรมอื่น (เช่น XAMPP, Laragon, IIS หรือ MySQL ตัวอื่น) กำลังเปิดใช้งานพอร์ตนั้นอยู่ ให้ปิดโปรแกรมนั้นก่อนแล้วกด Start ใหม่อีกครั้ง
- **Windows Defender Firewall เด้งถามตอนเปิดครั้งแรก:** กด **Allow access** (อนุญาตบน Private networks) เพื่อให้ Apache และ MySQL ทำงานบนเครื่องได้
- **ย้ายโฟลเดอร์ไปไดรฟ์อื่นได้ไหม?** ได้เลย! แค่กด **Stop All** แล้วปิดโปรแกรม จากนั้นย้ายโฟลเดอร์ `HimServ` ทั้งก้อนไปที่ใหม่ได้เลย โปรแกรมจะสร้างไฟล์ `httpd.conf` และ `my.ini` ใหม่ตามตำแหน่งปัจจุบันให้อัตโนมัติ

---

## โครงสร้างโฟลเดอร์แบบพกพา (Portable Architecture)

```text
HimServ/
├── himserv.exe            # ตัวโปรแกรม HimServ
├── bin/
│   ├── apache/            # Apache Lounge (bin/httpd.exe, modules/, conf/)
│   ├── php/               # PHP 8 Thread Safe (php-cgi.exe, php8apache2_4.dll, php.ini)
│   ├── mysql/             # MySQL Community ZIP (bin/mysqld.exe, bin/mysqladmin.exe)
│   └── mailpit/           # Mailpit (mailpit.exe)
├── etc/
│   └── apps/
│       └── phpMyAdmin/    # ไฟล์เว็บของ phpMyAdmin
├── data/
│   └── mysql/             # ข้อมูลฐานข้อมูล MySQL (สร้างอัตโนมัติเมื่อรันครั้งแรก)
├── www/                   # โฟลเดอร์เก็บโปรเจกต์เว็บไซต์
└── logs/                  # ไฟล์ Log ของ Apache และ MySQL
```

---

## สำหรับนักพัฒนา (Build เอง & แพ็กไฟล์แจกบน GitHub Releases)

### เทคโนโลยีที่ใช้
- **Backend:** Rust + Tauri v2 (`plugin-opener`, `plugin-shell`, `plugin-dialog`, `plugin-fs`)
- **Frontend:** React 19 + TypeScript + Vite + Tailwind CSS v4

### สิ่งที่ต้องติดตั้งในเครื่องพัฒนา
1. **Node.js** v20+ (`npm`)
2. **Rust Toolchain** (https://rustup.rs/)
3. **Visual Studio Build Tools** (เลือก Workload: `Desktop development with C++`)

### ลิงก์ดาวน์โหลด 5 ไฟล์ Binary (สำหรับตั้งชุดทดสอบที่ `C:\HimServ\`)
1. **Apache Lounge (Win64 VS17/VS18):** https://www.apachelounge.com/download/ → แตกเนื้อหาข้างใน `Apache24/` ไปวางใน `C:\HimServ\bin\apache\`
2. **PHP 8 (x64 Thread Safe ZIP):** https://windows.php.net/download/ → แตกไฟล์ไปวางใน `C:\HimServ\bin\php\` (คัดลอก `php.ini-development` เป็น `php.ini` และเปิด `extension=mysqli`, `pdo_mysql`, `mbstring`, `openssl`, `curl`)
3. **MySQL Community Server (Windows x64 ZIP Archive):** https://dev.mysql.com/downloads/mysql/ → แตกเนื้อหาไปวางใน `C:\HimServ\bin\mysql\`
4. **phpMyAdmin (All Languages ZIP):** https://www.phpmyadmin.net/downloads/ → แตกไฟล์ไปวางใน `C:\HimServ\etc\apps\phpMyAdmin\`
5. **Mailpit (Windows amd64 ZIP):** https://github.com/axllent/mailpit/releases/latest → วาง `mailpit.exe` ใน `C:\HimServ\bin\mailpit\`

### คำสั่งพัฒนาและสร้างไฟล์แพ็กแจก (Release)

```powershell
# 1. ติดตั้ง Dependencies ฝั่ง Frontend
npm install

# 2. รันโหมดพัฒนา (จะชี้ไปที่ C:\HimServ\ อัตโนมัติหากมีอยู่แล้ว หรือกำหนดผ่าน $env:HIMSERV_ROOT)
npm run tauri dev

# 3. Build + แพ็กไฟล์ Portable ZIP พร้อมอัปโหลดขึ้น GitHub Releases ในคำสั่งเดียว
npm run package
```

คำสั่ง `npm run package` จะสร้างไฟล์ **`dist-release/HimServ-vX.X.X-Portable-Win64.zip`** ที่รวม `himserv.exe` พร้อมทั้ง 5 ตัว (โดยไม่ติดข้อมูลฐานข้อมูลส่วนตัวใน `data/mysql/`) เพื่อให้คุณนำไปอัปโหลดที่หน้า **GitHub → Releases → Draft a new release** ได้ทันที
