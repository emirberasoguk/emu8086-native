# BLM325 Mikroişlemci Sistemleri — 2026-2027 Mevcut Ders Analizi (Hafta 1–7 + Müfredat)

> **Kaynaklar:** `/home/emir/Desktop/2026vize/mikroişlemciler/` altındaki `mps_26-27.pdf`, `week2-26.pdf` .. `week7-26-27.pdf`, `.parsed/*.md`, `extracted_images/all_images_ocr.txt`, `extracted_images/week6/*.png` ve `mikroislemciler_vize_hazirlik.md`.

---

## 1. Ders Künyesi ve Değerlendirme Yapısı

| Alan | Bilgi |
| :--- | :--- |
| **Ders Kodu & Adı** | **BLM325 — Mikroişlemci Sistemleri** (Kocaeli Üniversitesi) |
| **Öğretim Üyeleri** | **Doç. Dr. Meltem Kurt Pehlivanoğlu** (W-2 .. W-7), **Dr. Furkan Göz** (W-7'de birlikte belirtilmiş) |
| **Ders Bileşenleri** | Computer Architecture + Microcontrollers + Microprocessors + Assembly Language Programming (8086) |
| **Değerlendirme** | **%40 Laboratuvar (Vize yerine geçer)** + **%60 Final** |
| **Vize / Quiz Yapısı** | Vize notunu **5 uygulama quizinin ortalaması** oluşturur: `(QUIZ1 + QUIZ2 + QUIZ3 + QUIZ4 + QUIZ5) / 5`. Quizler **grup halinde** yapılır; duyurular `https://edestek2.kocaeli.edu.tr/` üzerinden paylaşılır. |
| **Kullanılan Emülatör** | **EMU8086 — Microprocessor Emulator v4.08** (Slaytlardaki sürüm: `v4.08`, lisanslı: `meltem`, aktivasyon anahtarı: `27R3VDEFYFX4N0VC3FRTQZX`). |
| **Kaynakça (İzlence)** | *Digital Logic and Microprocessor Design with Interfacing*, *Microprocessor Systems Design*, *Digital Design and Computer Architecture*, EMU8086 `quick start tutor` / `8086 assembler tutorials`, Erkan Uslu (YTÜ Mikroişlemci Sistemleri Ders Notları), Ş. Öztürk (*Intel 8086 ile Mikroişlemci Programlamaya Giriş*). |

---

## 2. Hafta Hafta Ders Konuları (Hafta 1–7 ve Hafta 8–16 İzlencesi)

> **Not:** Klasörde `week1` PDF'i bulunmamaktadır; 1. hafta izlencede yer alır, ayrıca giriş/izlence sunumu `mps_26-27.pdf` mevcuttur.

### İncelenen Haftalar (Hafta 1–7)

- **Hafta 1 (`mps_26-27.pdf` + İzlence):**
  - İzlence konusu: *Sayısal Mantık ve Sayısal Tasarım* (ayrı PDF yok).
  - `mps_26-27.pdf`: Dersin amacı, hedefleri, 16 haftalık izlence, 5-quiz değerlendirme kuralı, EMU8086 kurulum ve lisans anahtarı.
- **Hafta 2 (`week2-26.pdf` — Doç. Dr. Meltem Kurt Pehlivanoğlu):**
  - Bilgisayarın çalışma mantığı ve blok diyagramı (CU, ALU, Input, Memory, Output).
  - İletim yolları (Busses): Data Bus (çift yönlü, kelime uzunluğu), Address Bus (tek yönlü, $2^N$ bellek kapasitesi, PC ile adresi sürme), Control Bus.
  - Mikroişlemci içi birimler: CU, ALU (i-bit / 8-bit ALU diyagramları, fonksiyon seçim tablosu $S_2 S_1 S_0 C_{in}$), Fetch-Decode-Execute-Store döngüsü.
  - Mikroişlemcileri ayıran özellikler: Kelime uzunluğu (Byte 8, Word 16, Doubleword 32, Quadword 64), Saat frekansı ve komut çevrim süresi, Adresleme kapasitesi ($2^8=256$ B, $2^{16}=64$ KB, $2^{20}=1$ MB, $2^{32}=4$ GB), Register türleri (AC, Index X/Y, PC, SP, Status Register: C, Z, I, V, N bitleri), Adresleme türleri listesi.
  - Bellek kullanım mimarileri: **Von Neumann** vs **Harvard** (ve Modified Harvard).
  - Komut kümesi mimarileri: **CISC** (mikrokod ROM, FI-DI-EI-WB adımları, değişken uzunluk) vs **RISC** (tek çevrim, Load/Store, donanımsal icra, çok register).
  - Mikroişlemci tarihi: Intel 4004, 4040, 8008, 8080, MC6800, Altair 8800, 8085, 8086/8088, 80286, 80386 .. Core i9.
  - 8086'ya giriş: 16-bit veri yolu, 20-bit adres yolu (1 MB), $2^{16}=65536$ I/O portu, minimum/maximum mode, 5/8/10 MHz sürümleri, 2 aşamalı pipelining (6 byte kuyruk), BIU ve EU görevleri, 8086 register seti (`AX, BX, CX, DX, SI, DI, BP, SP, CS, DS, ES, SS, IP, FLAGS`).
- **Hafta 3 (`week3-26-27.pdf` — Doç. Dr. Meltem Kurt Pehlivanoğlu):**
  - 8086 register tablosu, BIU/EU diyagramı, geriye dönük x86 uyumluluğu.
  - Segmentasyon ve 20-bit Fiziksel Adres hesabı: `FA = Segment * 10h + Offset` (veya decimal ise `Segment * 16 + Offset`), `CS:IP` örneği (`1400h:1200h -> 15200h`, `0722h:0003h -> 07223h`, `1230h:0045h -> 12345h`).
  - Segment ve adres register çiftleri tablosu (`CS:IP`, `SS:SP/BP`, `DS:BX/SI/DI`, `ES:DI`).
  - 8086 Adresleme Modları:
    1. Hemen (Immediate)
    2. Doğrudan (Direct)
    3. Kaydedici (Register)
    4. Kaydedici Dolaylı (Register Indirect — `BX, BP, SI, DI`)
    5. `BASE + INDEX` (`[BX+SI]`, `[BX+DI]`, `[BP+SI]`, `[BP+DI]`; `BX ve BP asla toplanmaz!`)
    6. Yazmaç Göreli (Register Relative — `[BX+d8/d16]` vb.)
    7. `Base Relative + Index` (`[BX+SI+d8/d16]` vb.; `DS=100, BX=30, SI=70, disp=25 -> 1725` örneği)
  - Yasak işlemler: `MOV mem, mem` yok, segment register'a doğrudan immediate yok (`MOV DS, 1234h` hatalı).
  - Little-Endian yerleşimi (`2A8Bh` örneği: `10h -> 8Bh`, `11h -> 2Ah`).
  - Yığın adresleme (`PUSH CS` çalışır, `POP CS` assembler hatası verir; `SP-2` / `SP+2`).
  - Ayrılmış bellek bölgeleri (`0000h-03FFh` kesme vektörleri, `FFFF0h-FFFFFh` başlangıç/reset adresi) ve kesmeler.
  - 8086 komut grupları özeti (Veri taşıma, Aritmetik, Mantık, Dizgi, Denetim aktarma, İşlemci denetimi).
  - **EMU8086 başlangıç**: `.COM` ve `.EXE` şablonları, case-insensitivity (`ab=Ab=AB=aB`), yorum `;`, `DB`/`DW`/`DUP`/`EQU`, `LEA` vs `MOV reg, offset`, `MOV CX, sayi[BX]`, `XCHG`, `INC`, `DEC`, `XLATB`.
- **Hafta 4 (`week4-26-27.pdf` — Doç. Dr. Meltem Kurt Pehlivanoğlu):**
  - Segment-offset çiftleri hatırlatması.
  - `JMP` (koşulsuz dallanma) ve `LOOP` (`CX` sayacı ile döngü).
  - Aritmetik komutlar: `ADD`, `ADC`, `SUB`, `SBB`.
  - İşaret genişletme: `CBW` (AL -> AX), `CWD` (AX -> DX:AX).
  - Çarpma komutları: `MUL` (işaretsiz), `IMUL` (işaretli), 8-bit/16-bit sonuç yerleşimi (`AX` ve `DX:AX`), `CF=OF=0` koşulu, 8-bit/16-bit işaretli sınırlar (`-128..+127`, `-32768..+32767`).
- **Hafta 5 (`week5-26-27.pdf` — Doç. Dr. Meltem Kurt Pehlivanoğlu):**
  - Bölme komutları: `DIV` (işaretsiz) ve `IDIV` (işaretli); 8-bit (`AL` bölüm, `AH` kalan) ve 16-bit (`AX` bölüm, `DX` kalan) mekanikleri.
  - Yığın (Stack) mekaniği: LIFO, 16-bit (2 byte) yer kaplama, küçük değerlikli 8-bit önce yazılır, `PUSH` (`SP=SP-2`), `POP` (`SP=SP+2`), `PUSHA` (SP dahil tüm genel yazmaçlar; `SP` eski haliyle basılır), `POPA` (`SP` geri yüklenmez!).
  - 8086 16-bit Flag Register ayrıntıları: `CF, ZF, SF, OF, PF, AF, DF, IF` (ve diyagramda `TF`).
  - Bayrak değişim komutları: `STC, CLC, CMC, STD, CLD, STI, CLI, LAHF, SAHF, PUSHF, POPF`.
  - Mantıksal komutlar: `AND`, `OR`, `XOR`, `NOT` (hiçbir bayrağa etki etmez!), `TEST` (sonucu saklamaz, sadece bayrakları değiştirir). ASCII büyük/küçük harf dönüşümü (`'b' <-> 'B'` toplama/çıkarma vs bit maskeleme).
- **Hafta 6 (`week6-26-27.pdf` — Doç. Dr. Meltem Kurt Pehlivanoğlu):**
  - Program akış kontrol türleri: Koşulsuz (`JMP`), Tek bayrak kontrol eden koşullu atlamalar (`JZ/JE`, `JNZ/JNE`, `JC/JB/JNAE`, `JNC/JNB/JAE`, `JS/JNS`, `JO/JNO`, `JP/JPE`, `JNP/JPO`), İşaretli sayılar için atlamalar (`JG/JNLE`, `JL/JNGE`, `JGE/JNL`, `JLE/JNG`), İşaretsiz sayılar için atlamalar (`JA/JNBE`, `JB/JNAE/JC`, `JAE/JNB/JNC`, `JBE/JNA`).
  - `CMP operand1, operand2` (çıkarma yapar, sonucu saklamaz).
  - Döngü komutları: `LOOP`, `LOOPE`, `LOOPZ`, `LOOPNE`, `LOOPNZ`, `JCXZ`.
  - Kaydırma ve döndürme komutları: `SHR`, `SHL`, `SAR` (7. bit korunur, `OF=0`), `SAL` (`SHL` ile aynı), `ROR`, `ROL`, `RCR`, `RCL` (8-bit görsel diyagramlar ve `OF` değişimleri).
- **Hafta 7 (`week7-26-27.pdf` — Dr. Meltem Kurt Pehlivanoğlu & Dr. Furkan Göz):**
  - `DS` ve `ES` kullanımı: `.COM` (tek bölüt, 64KB, başlangıçta tüm segment registerlar aynı adresi gösterir) vs `.EXE` (çoklu bölüt, her segment 64KB; `0700h` vs `0710h/0711h/0721h` bellek diyagramları).
  - `extra segment` tanımlama ve `ES`'e yükleme (`mov ax, extra / mov es, ax`).
  - String (Dizi) komutları (operandsız): `MOVSB`, `MOVSW`, `LODSB`, `LODSW`, `STOSB`, `STOSW`, `CMPSB`, `CMPSW`, `SCASB`, `SCASW`.
  - `DF` (Direction Flag) ve `CLD` etkisi (`±1` byte, `±2` word).
  - Tekrarlama önekleri (Repeat prefixes): `REP`, `REPE` / `REPZ` (`ZF=1` iken), `REPNE` / `REPNZ` (`ZF=0` iken).

### İzlencede Yer Alan Kalan Haftalar (Hafta 8–16)

| Hafta | İzlence Konusu (`mps_26-27.pdf`) |
| :---: | :--- |
| **8** | Ara sınav/Değerlendirme |
| **9** | Mikrodenetleyiciler |
| **10** | Geliştirme ortamları (donanım ve yazılım) |
| **11** | **Assembly Dili Uygulama: Tanımlamalar ve Veri Yapıları** |
| **12** | **Assembly Dili Uygulama: Döngü İşlemleri** |
| **13** | **Assembly Dili Uygulama: Fonksiyonlar** |
| **14** | **Assembly Dili Uygulama: Fonksiyonlar** |
| **15** | **Assembly Dili Uygulama: Giriş/Çıkış Kesme** |
| **16** | Yarıyıl sonu sınavı |

---

## 3. Slaytlardaki TÜM 8086 Assembly Kodları, Komutlar ve Direktifler

### A. Hafta 3 Kod Örnekleri (`week3-26-27.pdf` & Ekran Görüntüleri)

**1. Hemen / Doğrudan / Dolaylı / İndeksli kısa örnekler:**
```assembly
MOV CL, 16h
MOV DI, 2ABFh
; MOV AL, 4567h  (Yanlış kullanım - 8 bitlik register AL)

MOV AX, [1000h]  ; 1000h adresindeki değeri AX e ata

MOV CL, 'A'
MOV CH, 'B'
MOV BX, 15Eh
MOV [BX], CX     ; DS:BX adresine BA veri aktarılır

MOV AL, BL
INC BX
DEC AL
SUB DX, CX

MOV AX, [BX]     ; AX <- DS:BX
MOV DX, [BX+DI]
; BX ve BP asla toplanmaz!

MOV AX, [BX + SI] + 25   ; ile MOV AX, [BX + SI+25] aynıdır

; Base Relative + Index örneği (DS=100, BX=30, SI=70 -> FA = 1725):
MOV AX, [BX + SI] + 25   ; 1725 fiziksel adresindeki değeri AX registerına at

; Segment register'a immediate atama hatası ve doğrusu:
; MOV DS, 1234h          ; Yanlıştır.
MOV AX, 1234h            ; önce registera
MOV DS, AX               ; sonra segment kaydedicisine değer atanır.

; Little-Endian örneği (Page 26 ekran görüntüsü):
MOV AX, 2A8BH
MOV [10H], AX

; Yığın testi:
PUSH CS                  ; çalışır
POP CS                   ; assembler hatası verir
```

**2. EMU8086 EXE şablonu ekran görüntüsü (`week3` Page 33 & 38):**
```assembly
; multi-segment executable file template.
data segment
    ; add your data here!
    pkey db "press any key...$"
ends

stack segment
    dw 128 dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov es, ax

    ; add your code here

    lea dx, pkey
    mov ah, 9
    int 21h        ; output string at ds:dx

    ; wait for any key....
    mov ah, 1
    int 21h

    mov ax, 4c00h  ; exit to operating system.
    int 21h
ends

end start ; set entry point and stop the assembler.
```

**3. Veri tanımlamaları ve `EQU` (`week3` Page 41–42):**
```assembly
org 100h

mov ax, faiz ; bu komutu kullandigimizda AX registerina faiz degiskeninin degerini atamis oluyoruz

ret

sayi1 db 12
Sayi2 dw 15h
sayilar2 db 3 dup(8) ; 3 tane 8 sakla dup(dublicate)
sayilar3 db 2 dup(1,2,3) ; 1,2,3,1,2,3 sakla
sayilar4 db 1,2,4 dup(3),4 ; 1,2,3,3,3,3,4 sakla
sayilar5 db 3 dup(?) ; 3 tane bos alan birak
sayilar6 dw 13h,124Fh,0021h ; sayı dizisi tanimlama
metin db 'okul'
faiz equ 8 ; faiz diye bir sabit tanimliyoruz
```

**4. `LEA` ve `OFFSET` (`week3` Page 45):**
```assembly
org 100h
; MOV ve LEA kullanimi
LEA BX, sayi ; sayi degiskeninin tutuldugu bellek adresi BX registerina atandi
MOV AX, [BX] ; BX registerinin gosterdigi bellek hucresindeki degeri AX registerina atadik
MOV BP, offset sayi ; BP registerina sayi degiskeninin bellek adresini atadik
ret
sayi dw 0BCDEh
end
```

**5. `LEA` ile dizi erişimi (`week3` Page 47–49):**
```assembly
org 100h
; MOV ve LEA kullanimi
LEA BX, sayilar ;sayilar dizisinin baslangic adresini BX e attik
MOV AL, [BX] ; BX in gosterdigi yerdeki degeri AL ye atadik yani dizinin ilk elemani
ret
sayilar db 5h,6h,7h,8h
end
```
```assembly
;dizide bir sonraki adrese ulaşma:
MOV AL, [BX+1] ; BX in gosterdigi yeri 1 arttır ordaki degeri AL ye atadik (byte tipinde olduğu için +1)
MOV AL, [BX+2] ; word tipinde olduğu için +2 yapmak gerekir çünkü word tipindeki her değişken bellekte 2 byte yer kaplıyor
```
```assembly
org 100h
MOV BX,0000h
MOV CX, sayi[BX]
MOV CX, sayi[BX+2]
ret
sayi dw 1234H, 5678H
```

**6. `XCHG` vs geçici register ile takas (`week3` Page 52–53):**
```assembly
org 100h
; XCHG kullanimi
MOV BL,2h
MOV BH,3h
; BL ile BH i yer degistirmek istersek
MOV AL,BL
MOV AH,BH
MOV BL,AH
MOV BH,AL
ret
sayilar db 5h,6h,7h,8h
end
```
```assembly
org 100h
; XCHG kullanimi
MOV BL,2h
MOV BH,3h
; BL ile BH i yer degistirmek istersek
XCHG BL,BH
ret
sayilar db 5h,6h,7h,8h
end
```

**7. `INC` / `DEC` ve `XLATB` (`week3` Page 55–57):**
```assembly
MOV AH,5
INC AH ; AH=6 olur

MOV AH,5
DEC AH ; AH=4 olur
```
```assembly
ORG 100h
LEA BX, sayilar ; sayilar dizisinin baslangic adresini BX registerina atadik
MOV AL, 2 ; kacinci indise ulasmak istiyorsak onu AL register icine atiyoruz dizi indisi 0 dan baslar
XLATB ; AL = 7h
RET
sayilar db 5h,6h,7h,8h
```

---

### B. Hafta 4 Kod Örnekleri (`week4-26-27.pdf`)

**1. `JMP`:**
```assembly
ORG 100h
MOV AL, 5

JMP atla
devam:
MOV AL,3

RET

atla:
MOV AL, 4
JMP devam
```

**2. `LOOP`:**
```assembly
org 100h

MOV AL, 5
MOV CX, 4 ; dongunun kac kez tekrar edecegini belirtiyoruz

dongu1:
INC AL
LOOP dongu1

ret
```

**3. `ADD` ve Bayrak/Bellek örnekleri:**
```assembly
org 100h

mov al,10
add al,20  ; al=1E

mov al,255  ; maksimum alinacak deger
add al,1    ; IF=1 zaten varsayilan geliyor
; CF=1 255+1=256  isaretsiz sayilarda tasma oldu
; ZF=1 oldu 256-256=0 islem sonucu 0 oldugundan ZF aktif oldu
; PF=1 1 bitlerin sayisi ciftse aktifti, 8 bitte 0 tane 1 var cift olarak goruyor PF aktif oluyor
; AF=1 sondaki 4 bitte tasma oldugundan AF aktif olur 1111 1111 + 0001 toplamasi

mov al,255
add al,5      ; 255+5=260-256 =4 AL de 04 bulunur

mov al,-2
add al,255    ; 255-2=253   ; AL de FD

mov ax,258
add ax,5      ; 258+5=263  ; AX 01 07

add sayi1,3   ; sayi1=253
mov bl,sayi1  ; BL=FD    253 HEX karsiligi

add [sayi1],5 ;253+5=258-256=2
mov bh,sayi1  ;BH=02 olur

ret

sayi1 db 250
```

**4. `SUB` ve `SBB`:**
```assembly
org 100h
mov al,1
sub al,3   ; -2 256-2=254 FE olur
ret
sayi1 db 250
```
```assembly
org 100h
mov al,1
sub al,3   ; -2 256-2=254 FE olur
; CF=1
sbb al,1   ; FE-1-1= FC
ret
sayi1 db 250
```

**5. `CBW` ve `CWD`:**
```assembly
org 100h

mov al,-3  ;FD=11111101   8. biti 1 AH icindeki 8 biti de 1 yapar (1111 1111) o yuzden AH FF olur
cbw

mov ax,0
mov ax,0FF5Fh    ;FF5F: 11111111 01011111   16. bit 1 oldugu icin
cwd
;DX icini 1 ile doldurur DX=FF FF (1111 1111 1111 1111) olur

ret
sayi1 db 5
```

**6. `MUL`:**
```assembly
org 100h
mov al,6
mov bl,2   ; ikinci carpilacak degeri baska registera atamalisiniz
mul bl     ; carpim sonucu AX te AX=000C

mov al,255
mov bl,2
mul bl     ; AX=01FE olur unsigned=510

mov ax,2
mul [sayi1] ; sonucu DX AX te gorurum    DX=0000 AX=0200 (unsigned= 512)

mov ax,65535 ; yani max 16-bitle ifade edebilecegim deger FFFF
mul sayi1    ; 65535*256=16776960  = 00FFFF00h     DX=00FF AX=FF00

ret
sayi1 dw 256
```

**7. `IMUL`:**
```assembly
; Sınır tanımlamaları slaytı:
sayi dw 1000000000000000b ; (-32768)
sayi2 dw 0111111111111111b ; (+32767)
sayi3 db 10000000b ; (-128)
sayi4 db 01111111b ; (+127)
```
```assembly
org 100h

mov ax,-2
mov bx,20
imul bx ; DX=FFFF AX=FFD8 -40

ret
sayi1 dw 256
```

---

### C. Hafta 5 Kod Örnekleri (`week5-26-27.pdf`)

**1. `DIV` ve `IDIV`:**
```assembly
org 100h
mov ax,115
div [sayi1] ; sonuc AL de kalan AH da tutulur AH=0 ise tam bolunuyor

mov dx,0001h
mov ax,1200h ;00011200h sayisi 70144 decimal
mov bx,5h ; 70144/5 = 14028 sayisi HEX olarak 36CC olur (AX=36CC) Kalan=4 (DX=0004)
div bx

mov ax,-20
mov bl,10
idiv bl
ret
sayi1 db 5
```

**2. `PUSHA` ve `POPA`:**
```assembly
org 100h
MOV AX,2323H
;PUSH AX
MOV BX,0BCD2H
MOV CX,4543H
MOV DX,1234H
MOV SI,1215H
MOV DI,6463H
PUSHA
;MOV AX,4646H
POPA
POP AX ; burda Stack islemi yapildigi icin SP konumunun degistigi gozlemlenebilir
ret
```
*(Ekran görüntülerinde `PUSH AX` yorumu kaldırılmış versiyonun ve `POP AX` sonrası `SP` değişiminin trace'i de gösterilmiş: `SP=FFFE -> FFFC (PUSH AX) -> FFEC (PUSHA) -> FFFE (POPA) -> 0000 (POP AX)` gibi).*

**3. Mantıksal işlemler (`AND`, `OR`, `XOR`, `NOT`, `TEST`):**
```assembly
; AND örneği:
org 100h
; b karakterini B ye donusturmek b=98 B=66
; 1. durum: -32 = 11100000 ile toplanabilir (98-32=66)
; 2. durum: 32 ile maskeleme 00100000 diger bir ifadeyle (11011111) degeriyle and leriz
mov al, 'b'
mov bl,11100000b
add al,bl ; deger ilk operand olan AL de tutulur
;2. durum
mov cl, 'b'
and cl,11011111b ; deger ilk operand olan CL de tutulur
ret
```
```assembly
; OR örneği:
org 100h
; B karakterini b ye donusturmek B=66 b=98
; 1. durum: 32 = 00100000 ile toplanabilir (66+32=98)
; 2. durum: 32 00100000 OR lanir
mov al, 'B'
mov bl,00100000b
add al,bl ; deger ilk operand olan AL de tutulur
;2. durum
mov cl, 'B'
or cl,00100000b ; deger ilk operand olan CL de tutulur
ret
```
```assembly
; XOR örneği:
org 100h
mov bl,00100000b
xor bl,10101001b
ret
```
```assembly
; NOT örneği:
org 100h
mov bl,00100000b
not bl
ret
```
```assembly
; TEST örneği:
org 100h
mov al,10000101b
test al,00000001b ; 10000101 AND 00000001 = 00000001 ZF=0
test al,00000010b ; 10000101 AND 00000010 = 00000000 AL deki deger 0 oldugu icin ZF=1
; islem sonucunda bulunan 1 bitlerinin sayisi cift oldugundan PF 1 olur
ret
```

---

### D. Hafta 6 Kod Örnekleri (`week6-26-27.pdf`)

**1. `JMP` (64KB CS içi):**
```assembly
org 100h
MOV AX,2025h
jmp label1
label2:
MOV AL,32h
ret
label1:
MOV AH,0F3h
jmp label2
```

**2. İşaretli karşılaştırma (`CMP`, `JL`, `JG`, `JMP`):**
```assembly
org 100h
MOV AL,-5
MOV AH,-20

CMP AL, AH ; AL deki degerle AH daki degeri karsilastirip AL deki deger AH dan kucuk mu buyuk mu esit mi
JL kucuk
JG buyuk
JMP esit

kucuk:
MOV BL, 4
jmp bitir
buyuk:
MOV BL,5
jmp bitir
esit:
MOV BL,6
jmp bitir
bitir:
ret
```

**3. Karakter karşılaştırma (`CMP`, `JE`, `JMP`):**
```assembly
org 100h
MOV AL,"C"
MOV AH,"c"

CMP AL, AH
JE esit
JMP esitdegil
geri:
MOV BL,30h
jmp bitir

esit:
MOV BL,AL
jmp bitir

esitdegil:
MOV BL,AH
jmp geri

bitir:
ret
```

**4. `LOOPNZ` örneği:**
```assembly
org 100h
MOV AL,2
MOV AH,2
MOV BL,1

SUB AL,AH ; zf=1

dongu1:
; zf=1 durumuna gecince bu dongu calismamali
INC BL
SUB AH,BL
loopnz dongu1

ret
```

**5. Kaydırma / Döndürme komutları (slayttaki sözdizimleri):**
- `SHR AL,1` (01011000 -> CF=0, 00101100, OF=0)
- `SHL AL,1` (01011000 -> CF=0, 10110000, OF=1)
- `SAR AL,1` (01011000 -> CF=0, 00101100, OF=0; 7. bit değişmez)
- `SAL AL,1` (01011001 -> CF=0, 10110010, OF=1)
- `ROR AL,1` (01011001 -> CF=1, 10101100, OF=1)
- `ROL AL,1` (01011001 -> CF=0, 10110010, OF=1)
- `RCR` / `RCL` (8-bit + CF üzerinden dönüş açıklaması)

---

### E. Hafta 7 Kod Örnekleri (`week7-26-27.pdf`)

**1. `.COM` dosyasında `DS` ve `ES` aynı alanı gösterir:**
```assembly
org 100h
LEA SI, sayi1
LEA DI,sayi2
MOV AL,[DI]
MOV BL,DS:[DI]
MOV CL,ES:[DI]

ret
sayi1 db 5
sayi2 db 4
sayi3 db 3
```

**2. `.EXE` dosyasında `DS` ve `ES` aynı `data segment`i gösterir:**
```assembly
; multi-segment executable file template.

data segment
    ; veri tanimlamalar data segmentte yapilir

    sayi1 db 5
    sayi2 db 4
    sayi3 db 3
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax      ; DS ve ES ayni yeri gosterecek
    mov es, ax

    LEA SI, sayi1
    LEA DI,sayi2

    MOV AL,[DI]
    MOV BL,DS:[DI]
    MOV CL,ES:[DI]

    mov ax, 4c00h ; exit to operating system.
    int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**3. `.EXE` dosyasında ayrı `extra segment` tanımlama (`DS` vs `ES` farkı):**
```assembly
data segment
    sayi1 db 5
    sayi2 db 4
    sayi3 db 3
ends

extra segment
    sayi4 db 6
    sayi5 db 7
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov ax, extra
    mov es, ax

    LEA SI,sayi1
    LEA DI,sayi2

    MOV AL,[DI]
    MOV CL,ES:[DI]

    mov ax, 4c00h ; exit to operating system.
    int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**4. `MOVSB` ile döngüsel kopyalama:**
```assembly
data segment      ;DS:SI
    kaynak db 1,2,3,4
ends

extra segment   ; ES:DI
    hedef db 4 dup(0)
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov ax, extra
    mov es, ax

    cld   ; df=0
    mov cx,4
    lea SI,kaynak
    lea DI,hedef

    dongu:
    movsb  ; SI ve DI otomatik olarak artar
    loop dongu

    mov ax, 4c00h ; exit to operating system.
    int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**5. `LODSB` ile döngüsel okuma:**
```assembly
data segment      ;DS:SI
    kaynak db 1,2,3,4
ends

extra segment   ; ES:DI
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov ax, extra
    mov es, ax

    cld   ; df=0
    mov cx,4
    lea SI,kaynak

    dongu:
    lodsb  ; SI otomatik olarak artar
    loop dongu

    mov ax, 4c00h ; exit to operating system.
    int 21h ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**6. `STOSB` ile `ES:DI` bölgesine yazma:**
```assembly
data segment      ;DS:SI
ends

extra segment   ; ES:DI
    hedef db 4 dup(0)
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov ax, extra
    mov es, ax

    cld   ; df=0
    mov cx,4
    lea DI,hedef

    dongu:
    mov al,cl
    stosb  ; DI otomatik olarak artar
    loop dongu

    mov ax, 4c00h ; exit to operating system.
    int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**7. `REP MOVSB` örneği (slayttaki hali):**
```assembly
data segment      ;DS:SI
    kaynak db 1,2,3,4
ends

extra segment   ; ES:DI
    hedef db 4 dup(0)
ends

stack segment
    dw   128  dup(0)
ends

code segment
start:
; set segment registers:
    mov ax, data
    mov ds, ax
    mov ax, extra
    mov es, ax

    cld   ; df=0
    mov cx,4
    rep movsb

    mov ax, 4c00h ; exit to operating system.
    int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```
*(Dikkat: Slaytta burada `lea si, kaynak` ve `lea di, hedef` satırları yazılmamış, ancak ikisi de segmentlerinin 0. ofsetinde yer aldığı için `SI=0, DI=0` başlangıç değerleriyle emülatörde çalışır; normalde `lea si, kaynak` ve `lea di, hedef` yazılmalıdır.)*

### F. Hafta 1–7'de Anlatılan Tüm Komut ve Direktif Envanteri

- **Veri Taşıma:** `MOV`, `XCHG`, `LEA`, `XLATB` (listede ayrıca `XLAT`, `LDS`, `LES`, `IN`, `OUT` geçer), `PUSH`, `POP`, `PUSHA`, `POPA`, `PUSHF`, `POPF`, `LAHF`, `SAHF`.
- **Aritmetik:** `ADD`, `ADC`, `INC`, `SUB`, `SBB`, `DEC`, `CBW`, `CWD`, `MUL`, `IMUL`, `DIV`, `IDIV`, `CMP` (listede ayrıca `NEG`, `AAA`, `DAA`, `AAS`, `DAS`, `AAM`, `AAD`).
- **Mantık, Kaydırma, Döndürme:** `AND`, `OR`, `XOR`, `NOT`, `TEST`, `SHL`, `SAL`, `SHR`, `SAR`, `ROL`, `ROR`, `RCL`, `RCR`.
- **Akış Kontrolü & Döngü:** `JMP`, `JE`/`JZ`, `JNE`/`JNZ`, `JG`/`JNLE`, `JL`/`JNGE`, `JGE`/`JNL`, `JLE`/`JNG`, `JA`/`JNBE`, `JAE`/`JNB`/`JNC`, `JB`/`JNAE`/`JC`, `JBE`/`JNA`, `JO`, `JNO`, `JS`, `JNS`, `JP`/`JPE`, `JNP`/`JPO`, `JCXZ`, `LOOP`, `LOOPE`/`LOOPZ`, `LOOPNE`/`LOOPNZ`, `RET`, `INT` (listede ayrıca `CALL`, `RETF`, `INTO`, `IRET`).
- **Dizi (String) & Tekrarlama:** `MOVSB`, `MOVSW`, `LODSB`, `LODSW`, `STOSB`, `STOSW`, `CMPSB`, `CMPSW`, `SCASB`, `SCASW`, `REP`, `REPE`/`REPZ`, `REPNE`/`REPNZ`.
- **Bayrak & İşlemci Denetimi:** `STC`, `CLC`, `CMC`, `STD`, `CLD`, `STI`, `CLI`, `NOP`, `HLT` (listede `WAIT`, `ESC`, `LOCK`).
- **Direktifler / Sözde Komutlar:** `ORG 100h`, `DB`, `DW`, `DUP(...)`, `DUP(?)`, `EQU`, `OFFSET`, `SEGMENT` / `ENDS` (`data segment`, `extra segment`, `stack segment`, `code segment`), `END`, `END start`.

---

## 4. Hocanın Tercih Ettiği EMU8086 Konvansiyonları

1. **Program Şablonu (`.COM` vs `.EXE`):**
   - **Hafta 3–6 (Tek segmentli küçük örnekler):** Tamamen EMU8086 **COM template** (`ORG 100h` en üstte, kod bitiminde `RET`, değişkenler `RET`'in **altında**, bazen sonda `END`).
   - **Hafta 7 (Çok segmentli ve String örnekleri):** Tamamen EMU8086 **EXE template** (`data segment ... ends`, opsiyonel `extra segment ... ends`, `stack segment / dw 128 dup(0) / ends`, `code segment / start: ... end start`).
   - **Kullanılmayanlar:** `.model small`, `.stack 100h`, `.data`, `.code`, `MOV AX, @DATA`, `MAIN PROC` / `ENDP` gibi MASM basitleştirilmiş direktifleri **hiç kullanılmamıştır** (Hafta 1–7 arasında yok; Hafta 13–14'teki "Fonksiyonlar" için takip edilmeli).
2. **Segment Register Başlatma:**
   - COM dosyasında segment başlatma yok (`CS=DS=ES=SS`).
   - EXE dosyasında `mov ax, data` + `mov ds, ax` ve ihtiyaca göre `mov ax, data` / `mov ax, extra` + `mov es, ax` şeklinde **isimlendirilmiş segment** (`data`, `extra`) üzerinden yüklenir.
3. **`INT 21h` Kullanımı:**
   - Her EXE programının sonunda standart çıkış:
     ```assembly
     mov ax, 4c00h ; exit to operating system.
     int 21h       ; exit to operating system.
     ```
   - EMU8086 EXE şablon ekran görüntüsünde (W-3) görülen diğer iki fonksiyon: `AH=09h` (`DS:DX` `$`-sonlu string yazdırma) ve `AH=01h` (klavyeden tek karakter okuma). Henüz Hafta 1–7'de kendi kod örneklerinde G/Ç kullanılmamış (G/Ç Kesme konusu İzlence Hafta 15'te).
4. **`emu8086.inc` Kullanımı:**
   - Hafta 1–7 slaytlarında `include 'emu8086.inc'` veya `PRINTN`, `SCAN_NUM` vb. makrolar **hiç kullanılmamıştır**.
5. **Değişken, Sabit ve Adresleme Alışkanlıkları:**
   - Veri tanımlama: `DB`, `DW`, `DUP(değer)`, `DUP(?)`, karakter/string için tek veya çift tırnak (`'okul'`, `'b'`, `"C"`, `"press any key...$"`).
   - Sabit: `EQU` (`faiz equ 8`).
   - Adresleme sözdizimi: Değişken değerine erişimde hem `sayi1` hem `[sayi1]` kullanılıyor (`add sayi1, 3`, `add [sayi1], 5`, `mul [sayi1]`, `mul sayi1`, `div [sayi1]`); dizi erişiminde `LEA BX, sayilar` + `[BX+1]` veya `sayi[BX+2]`; açık segment ön eki olarak `DS:[DI]`, `ES:[DI]` yazılıyor.
   - Etiket adları: Türkçe açıklayıcı isimler (`atla:`, `devam:`, `dongu1:`, `dongu:`, `kucuk:`, `buyuk:`, `esit:`, `esitdegil:`, `geri:`, `bitir:`) ve Türkçe yorumlar.

---

## 5. Sınav Tuzakları, Tekrar Eden Soru Kalıpları ve Slayt İncelikleri

### A. Kavramsal ve Kodlama Tuzakları
1. **Fiziksel Adres Hesabı (`Segment * 10h + Offset`):**
   - Hex ile çarparken `10h` (sağa bir `0` ekle), decimal ile çarparken `16` kullanılır. `BP` kullanıldığında varsayılan segment **`SS`**, `BX/SI/DI` kullanıldığında **`DS`**, string hedeflerinde (`[DI]` -> `ES:[DI]`) **`ES`** dir.
2. **Geçersiz Operand Kuralları:**
   - `MOV [1000h], [2000h]` (bellek -> bellek yasak).
   - `MOV DS, 1234h` (segment register'a doğrudan immediate yasak; önce `AX`'e alınmalı).
   - `POP CS` / `MOV CS, AX` (assembler hatası).
   - `[BX+BP]` veya `[SI+DI]` (iki base veya iki index toplanamaz).
   - 8-bit register'a 16-bit değer (`MOV AL, 4567h`).
3. **Little-Endian & Yığın:**
   - Bellekte ve Stack'te **düşük bayt (`AL`) düşük adrese**, yüksek bayt (`AH`) yüksek adrese yazılır.
   - Stack sadece **16-bit (2 byte)** çalışır ve aşağı büyür (`PUSH` -> `SP=SP-2`, `POP` -> `SP=SP+2`).
   - `POPA`, yığından `SP`'yi geri yüklemez (sadece 2 byte atlar); `PUSHA`/`POPA` sonrası ekstra stack işlemi yapılmamalıdır uyarısı slaytta vurgulanmıştır.
4. **Bayrak İstisnaları ve İşaretli/İşaretsiz Ayrımı:**
   - `ADD AL, 1` (`AL=255` iken): `CF=1, ZF=1, PF=1` (0 adet 1 biti çift kabul edilir), `AF=1`.
   - `INC` / `DEC`: **`CF` bayrağını değiştirmez!**
   - `NOT`: **Hiçbir bayrağı etkilemez!**
   - `AND`, `OR`, `XOR`, `TEST`: `CF=0, OF=0`; `TEST` sonucu kaydetmez, sadece bayrakları günceller.
   - `CMP` sonrası işaretli sayılarda **`JG`/`JL`/`JGE`/`JLE`**, işaretsizlerde **`JA`/`JB`/`JAE`/`JBE`** kullanılmalıdır (`AL=-5, AH=-20` örneğinde `JL`/`JG` kullanılması özellikle vurgulanmış).
5. **Çarpma / Bölme & Genişletme Tuzakları:**
   - `MUL`/`IMUL` ikinci çarpanı register veya RAM hücresi olmalı (immediate olmaz). 8-bitte sonuç `AX`, 16-bitte `DX:AX`.
   - `DIV`/`IDIV` öncesi işaretli bölmede `CBW`/`CWD` gereklidir; 8-bit bölmede bölüm **`AL`**, kalan **`AH`** (tam bölünmede `AH=0`); 16-bitte bölüm **`AX`**, kalan **`DX`**.
   - `DIV` taşması (`AL > 255` veya `AX > 65535`) veya sıfıra bölme Interrupt 0 üretir.
6. **Döngü ve `JCXZ` / `LOOPNZ` Tuzakları:**
   - `CX=0` iken `LOOP` yapılırsa `CX-1 = FFFFh` olup 65536 kez döner -> `JCXZ` ile korunmalıdır.
   - `LOOPNZ` / `LOOPNE` (`ZF=0` ve `CX!=0` iken devam eder): Hafta 6 örneğinde `SUB AL, AH` ile `ZF=1` yapılsa bile **`dongu1` gövdesi en az 1 kez çalışır**, ancak gövdedeki `SUB AH, BL` (`2 - 2 = 0`) sonucu yeniden `ZF=1` yaptığı için `LOOPNZ` zıplamaz ve döngüden çıkar! (Bu, slayttaki incelikli bir kontrol sorusudur).
7. **Kaydırma / Döndürme (`OF` ve `SAR`):**
   - `SAR` en soldaki işaret bitini korur (`OF=0` kalır); `SHR` sol tarafa `0` sokar.
   - `RCR` / `RCL` önce mevcut `CF` değerini kullanır, sonra kaydırma yapar.
   - 1'den fazla bit kaydırmada sayı `CL` registerına konur (`MOV CL, ...`).
8. **String ve Segment Tuzakları (`DS:SI` vs `ES:DI`):**
   - Hafta 7'nin ana tuzağı: `extra segment` ayrı tanımlandığında `LEA DI, sayi2` (`data segment` içindeki değişken) yapılıp `MOV CL, ES:[DI]` okunursa **`ES` başka bir segmenti gösterdiği için `sayi2` değil `extra segment`'in o ofsetindeki veri (`sayi5` vb.) okunur!**
   - `MOVSB`/`CMPSB` vb. `DS:SI` ve `ES:DI` kullanır; yönü `CLD` (`DF=0`, artan) / `STD` (`DF=1`, azalan) belirler; byte işlemlerinde `±1`, word işlemlerinde `±2` güncellenir.
   - `REPE`/`REPZ` `ZF=1` olduğu sürece, `REPNE`/`REPNZ` `ZF=0` olduğu sürece devam eder.

### B. Slaytlarda Gözlenen Küçük Yazım/Baskı Hataları (Karışıklık Yaşamamak İçin)
- `week2-26.md` satır 745: "Tekrarlı işlemlerde tekrar sayısını saklar **(CH)**" yazılmış — doğrusu **`CX`** (ve alt satırda `CL` kaydırma sayacı).
- `week3-26-27.md` satır 538: `MOV AL, [BX+2]` yazılıp "word tipinde olduğu için +2" denmiş — word okumak için hedef register 16-bit (`AX`) olmalıdır (`AL` sadece alt byte'ı alır).
- `week7-26-27.pdf` son kod örneği (`REP MOVSB`): `lea si, kaynak` ve `lea di, hedef` satırları slaytta unutulmuş; normal pratikte mutlaka eklenmelidir.
- `week7-26-27.pdf` metin çıkarımında `ES:[DI]` ve `DS:[SI]` karakterleri PDF font kodlaması yüzünden `ES:*DI+` ve `DS:*SI+` olarak çıkmıştır (doğrusu köşeli parantezdir).

---

## 6. Güven Skoru ve Açık Sorular

- **Güven Skoru:** **0.97 / 1.00**
  - Klasördeki tüm 7 PDF (`mps_26-27.pdf`, `week2`–`week7`), `.parsed/*.md`, `pdftotext` çıktıları ve `extracted_images/` OCR çıktıları çapraz doğrulandı; Hafta 6'daki şeffaf/renkli PNG tabloları da ek görüntü işleme + OCR ile çözüldü.
- **Açık Sorular:**
  1. **Hafta 11–15 Uygulama Stili:** Hafta 11–15 ("Tanımlamalar ve Veri Yapıları", "Döngü İşlemleri", "Fonksiyonlar", "Giriş/Çıkış Kesme") ders notları henüz mevcut değil; özellikle Hafta 13–14'te hocanın `PROC`/`ENDP`/`CALL`/`RET` konvansiyonunu mu yoksa `emu8086.inc` makrolarını mı kullanacağı bu haftaların notları geldiğinde netleşecektir.
  2. **5 Uygulama Quizinin Formatı:** `mps_26-27.pdf` içinde quizlerin grup halinde olacağı ve detayların `edestek2` üzerinden duyurulacağı yazıyor; quiz soru tiplerinin (ör. emülatör çıktısı / register-bayrak takibi vs. sıfırdan assembly kod yazma) geçmiş dönem quizleriyle karşılaştırılması faydalı olacaktır.
