# HimServ — Portable Local Web Development Control Panel

**HimServ** คือโปรแกรมจำลองสภาพแวดล้อมการพัฒนาเว็บ (Local Web Development Control Panel สไตล์ Laragon) สำหรับ Windows ที่ทำงานเร็ว น้ำหนักเบา พกพาได้ (Portable) และมีหน้าตาโทนมืด (Dark Mode) ที่สะอาดตา

มาพร้อมชุดเครื่องมือครบในตัว: **Apache + PHP 8 + MySQL + phpMyAdmin + Mailpit**

[![Download Latest Release](https://img.shields.io/badge/Download-HimServ_v1.0.0_Portable_(Windows_x64)-10b981?style=for-the-badge&logo=windows)](https://github.com/IsmeHim/HimServ/releases/download/v1.0.0/HimServ-v1.0.0-Portable-Win64.zip)
[![All Releases](https://img.shields.io/badge/GitHub-All_Releases-1f2937?style=for-the-badge&logo=github)](https://github.com/IsmeHim/HimServ/releases/latest)

---

## ดาวน์โหลดและเริ่มใช้งานใน 3 ขั้นตอน (สำหรับผู้ใช้ทั่วไป)

ไม่ต้องติดตั้งโปรแกรมลง Windows และไม่ต้องตั้งค่า Path เอง:

1. **ดาวน์โหลดไฟล์พร้อมใช้งาน (All-in-One ZIP):**
   กดปุ่มสีเขียวด้านบนเพื่อดาวน์โหลดไฟล์ **`HimServ-v1.0.0-Portable-Win64.zip`** ทันที (หรือดูเวอร์ชันทั้งหมดที่หน้า [**GitHub Releases**](https://github.com/IsmeHim/HimServ/releases/latest))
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

## การปรับแต่งหรือเปลี่ยนเวอร์ชันเอง (Custom / Upgrade Components)

หากคุณต้องการเปลี่ยนหรืออัปเดตเวอร์ชันของ **Apache, PHP, MySQL, phpMyAdmin หรือ Mailpit** ด้วยตัวเอง ให้กด **Stop All** ในโปรแกรม HimServ ก่อน จากนั้นดาวน์โหลดไฟล์ `.zip` เวอร์ชันที่ต้องการแล้วนำไปวางแทนที่ตามโฟลเดอร์ด้านล่าง:

| โปรแกรม | ลิงก์ดาวน์โหลดอย่างเป็นทางการ | ไฟล์ที่เลือก | ตำแหน่งโฟลเดอร์ที่นำไปวาง |
|---|---|---|---|
| **Apache** | [Apache Lounge](https://www.apachelounge.com/download/) | `Win64 VS17/VS18 (.zip)` | แตกไฟล์ทั้งหมดข้างใน `Apache24/` ไปวางใน **`bin/apache/`** *(ให้มี `bin/apache/bin/httpd.exe`)* |
| **PHP** | [PHP for Windows](https://windows.php.net/download/) | **x64 Thread Safe (ZIP)** *(ต้องเป็น Thread Safe เท่านั้น)* | แตกไฟล์ทั้งหมดไปวางใน **`bin/php/`** *(ให้มี `bin/php/php8apache2_4.dll`)* |
| **MySQL** | [MySQL Community](https://dev.mysql.com/downloads/mysql/) | `Windows (x86, 64-bit), ZIP Archive` | แตกไฟล์ทั้งหมดข้างในไปวางใน **`bin/mysql/`** *(ให้มี `bin/mysql/bin/mysqld.exe`)* |
| **phpMyAdmin** | [phpMyAdmin](https://www.phpmyadmin.net/downloads/) | `all-languages.zip` | แตกไฟล์ทั้งหมดไปวางใน **`etc/apps/phpMyAdmin/`** *(ให้มี `index.php`)* |
| **Mailpit** | [Mailpit Releases](https://github.com/axllent/mailpit/releases/latest) | `mailpit-windows-amd64.zip` | แตกแล้วนำ `mailpit.exe` ไปวางใน **`bin/mailpit/mailpit.exe`** |

### ข้อแนะนำเพิ่มเติมเมื่อเปลี่ยนเวอร์ชัน
- **เปลี่ยนเวอร์ชัน PHP:** ไม่ต้องแก้ `php.ini` เอง — เมื่อกด **Start** หรือ **Reload Apache** โปรแกรม HimServ จะตั้งค่า `extension_dir` และเปิด Extension มาตรฐาน (`mysqli`, `pdo_mysql`, `fileinfo`, `gd`, `intl`, `zip`, `curl`, `openssl`, `mbstring`) ให้อัตโนมัติ
- **เปลี่ยนเวอร์ชัน MySQL ข้ามรุ่นใหญ่:** แนะนำให้ **Export ฐานข้อมูล (`.sql`)** เก็บไว้ก่อน หากต้องการเริ่มฐานข้อมูลใหม่สะอาดๆ ให้สำรองแล้วล้างโฟลเดอร์ `data/mysql/` ก่อนกด Start MySQL เพื่อให้ระบบ Auto-Initialize ใหม่ครับ
