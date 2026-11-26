# Kocaeli Üniversitesi Mikroişlemciler (MUH427 / BLM323 / BLM325) Ders Arşivi Analizi

- **Kaynak Dizin:** `/home/emir/KOCAELİ_UNİVERSİTESİ/KOCAELİ ÜNİVERSİTESİ/4 Sınıf/1/Mikroişlemciler/Ders Notları/`
- **Öğretim Üyesi:** Dr. Meltem KURT PEHLİVANOĞLU
- **Analiz Tarihi:** 2026-11-22

---

## 1. Ders Materyalleri İçindekiler Tablosu (`1.pdf` – `13.pdf` ve Ek Dosyalar)

| Dosya | PDF Başlığı / Hafta | Sayfa Sayısı | Ana Konular | emu8086 / 8086 Assembly Kodu Var mı? |
|---|---|---:|---|---|
| `1.pdf` | `BLM 323` / `MUH427 MİKROİŞLEMCİLER` (W-1) | 7 | Ders gün/saati (1. & 2. Öğretim), ders amacı, içerik, değerlendirme (%30 Vize, %70 Final), lab/quiz/proje bilgisi (5 Uygulama Lab) | Hayır |
| `2.pdf` | `MİKROİŞLEMCİLER` (W-2) | 51 | Sayısal mantık (pozitif/negatif mantık), sayı sistemleri (Decimal, Binary, Octal, Hex), 2'ye tümleyen, taşma, lojik kapılar, MUX/DEMUX, Encoder/Decoder, Flip-Flop, Sequential Logic | Hayır |
| `3.pdf` | `MİKROİŞLEMCİLER` (W-3) | 39 | Bilgisayar blok diyagramı, bus yapıları (Data/Address/Control Bus), RAM/ROM okuma-yazma, mikroişlemcinin çalışması | Hayır |
| `4.pdf` | `MİKROİŞLEMCİLER` (W-4) | 66 | Von Neumann vs. Harvard mimarileri, ISA, CISC vs. RISC, mikrokod, mikroişlemci çağı, 8086 mikroişlemcisi giriş ve Flag Register | Hayır (teorik) |
| `5.pdf` | `MİKROİŞLEMCİLER` (W-5) | 48 | Transistör/çekirdek/önbellek hatırlatma, 8086 register yapısı, segmentasyon (`FA = segment * 16 + offset`), **8086 adresleme modları**, yığın (`PUSH`/`POP`), 8086 komut kümesi özeti, makine kodu (Little Endian) örneği | Kısmi (kısa komut/adresleme/stack parçacıkları; tam `.com`/`.exe` şablonu yok) |
| `6.pdf` | `MİKROİŞLEMCİLER` (W-6) | 32 | Bellek adresleme, **bellek haritası & kod çözücü tasarımı** (4K×8 / 8K×8 RAM-ROM), seri (RS232) ve paralel portlar, ADC/DAC, mikrodenetleyicilere giriş (CISC/RISC, Von Neumann/Harvard) | Hayır |
| `7.pdf` | `MİKROİŞLEMCİLER` (W-7) | 41 | **TI MSP430** 16-bit RISC mikrodenetleyici ailesi (FRAM, ACLK/MCLK/SMCLK, VLO/LFXT/DCO/XT, 16 register R0–R15, 27 core + 24 emulated instruction, 7 adresleme modu, CCS v10) | **Hayır** (yalnızca MSP430 RISC Assembly örnekleri: `mov.w`, `mov.b`) |
| `8.pdf` | `MİKROİŞLEMCİLER` (W-9) | 27 | Vize soruları (teorik + stack + bellek tasarımı), 8086 BIU/EU, segment:offset çiftleri, **emu8086 kurulum/aktivasyon**, `.com` ve `.exe` şablonları, `DB`/`DW`/`DUP`/`EQU`, `INT 21h (4C00h)` çıkış | **Evet** (vize stack kodları, emu8086 IDE ekran görüntüleri, `DB`/`DW`/`EQU` sözdizimi) |
| `9.pdf` | `MİKROİŞLEMCİLER` (W-10) | 38 | `LEA` / `OFFSET`, dizi indis erişimi (`[SI+1]`, `[SI+2]`), `XCHG`, `INC`/`DEC`, `XLATB`, `JMP`, `LOOP`, dizi/string kopyalama, ters çevirme, indis tablosuyla kopyalama | **Evet** (9 tam/parça emu8086 programı) |
| `10.pdf` | `MİKROİŞLEMCİLER` (W-11) | 51 | Stack (`PUSH`/`POP`, `PUSHA`/`POPA`), 8086 Flag Register (CF, ZF, SF, OF, PF, AF, DF, IF), bayrak komutları (`STC/CLC/CMC/STD/CLD/STI/CLI/LAHF/SAHF/PUSHF/POPF`), aritmetik (`ADD/ADC/SUB/SBB/MUL/IMUL/DIV/IDIV/CBW/CWD`), mantıksal (`AND/OR/XOR/NOT/TEST`), dizi uygulama soruları | **Evet** (16+ emu8086 programı) |
| `11.pdf` | `MİKROİŞLEMCİLER` (W-12) | 39 | Program akış kontrolü: `JMP`, `CMP`, -127/+128 byte dallanma sınırı, tek opcode eşdeğerleri (`JNB`/`JAE`/`JNC`), tek bayrak dallanmaları (`JNZ`/`JZ`/`JC`), işaretli (`JL`/`JG`) ve işaretsiz (`JE`) dallanmalar, `LOOPNZ`, kaydırma/döndürme (`SHR/SHL/SAR/SAL/ROR/ROL/RCR/RCL`), 6 uygulama sorusu | **Evet** (13 emu8086 programı) |
| `12.pdf` | `MİKROİŞLEMCİLER` (W-13) | 39 | `.com` vs `.exe` `DS`/`ES` segmentleri (`data`/`extra`/`stack`/`code segment`), string komutları (`MOVSB`, `MOVSW`, `LODSB`, `LODSW`, `STOSB`, `STOSW`, `CMPSB`, `CMPSW`, `SCASB`, `SCASW`), tekrar önekleri (`REP`, `REPE/REPZ`, `REPNE/REPNZ`), **Prosedürler (`PROC`/`ENDP`, `CALL`/`RET`)** ve **Makrolar (`MACRO`/`ENDM`, `LOCAL`)** | **Evet** (13 tam `.exe`/`.com` emu8086 programı) |
| `13.pdf` | `MİKROİŞLEMCİLER` (W-14) | 39 | Kesmeler (Donanım/Yazılım), **BIOS Video Kesmeleri (`INT 10h`)**, **BIOS Klavye Kesmeleri (`INT 16h`)**, **MS-DOS Kesmeleri (`INT 21h`)**: karakter/string I/O, tarih/saat (`2Ah`/`2Ch`), emu8086 sanal dosya sistemi (`C:\emu8086\vdrive\x`, `MyBuild`) ile sürücü/klasör/dosya işlemleri (`0Eh`, `19h`, `39h`, `3Ah`, `3Bh`, `3Ch`, `3Eh`, `3Fh`, `40h`, `41h`, `42h`, `47h`, `4Ch`, `56h`) | **Evet** (16 emu8086 programı + tam kesme tabloları) |
| `mps_odev1.pdf` | `MİKROİŞLEMCİLER ÖDEV-1` | 4 | 8-bit veri yolu / 16-bit adres yolu sistemde 8K×8 RAM/ROM kullanarak 24K×8 RAM (`$0000`) ve 16K×8 ROM (`$8000`) kod çözücü devresi + doğruluk tablosu ödevi (LaTeX teslim) | Hayır |
| `Take Home Exams Template-Mikroislemciler.zip` | `MUH427` LaTeX Şablonu | — (`homework.cls`, `main.tex`) | Öğrenci grup ödevleri / Take Home Exams 1-2 için LaTeX şablonu | Hayır |
| `Mikroişlemciler Dersi 3. Hafta Ders Ek-Videolar-20210108.zip` | 3. Hafta Ek Videolar | — (2 `.flv` video) | `Arithmetic_Logic_Unit.flv` (8.96 MB), `CPU1_busses.flv` (2.74 MB) | Hayır |

---

## 2. Tüm emu8086 / 8086 Assembly Kod Örnekleri (Birebir / Verbatim Çıkarım)

> **Not:** `7.pdf` tamamen TI MSP430 RISC mikrodenetleyicisine ayrılmıştır ve emu8086/8086 kodu içermez. Tüm emu8086/8086 kodları `8.pdf`–`13.pdf` (ve teorik ön hazırlık parçacıkları olarak `5.pdf`) içinde yer almaktadır. Yan yana iki sütun halinde verilen slayt kodları aşağıda ayrı bloklar olarak temiz biçimde ayrıştırılmıştır.

### 2.1. `5.pdf` İçindeki Kısa 8086 Kod Parçacıkları (Referans Amaçlı)

**5.pdf — Adresleme Modları ve Stack Örneği:**
```asm
; Hemen Adresleme
MOV CL, 16h
MOV DI, 2ABFh
MOV AL, 4567h ; (Yanlış kullanım-8 bitlik register AL)

; Doğrudan Adresleme
MOV AX, [1000h] ; 1000h adresindeki değeri AX e ata
MOV AL, DATA

; Register Dolaylı / Base+Index / Relative
MOV AX, [BX]
MOV DX, [BX+DI]
MOV AX, [BX + SI] + 25 ; MOV AX, [BX + SI+25] ile aynıdır

; Segment Register Ataması
MOV DS, 1234 ; Yanlıştır
MOV AX, 1234
MOV DS, AX

; Yığın Adresleme
PUSH CS ; çalışır
POP CS  ; assembler hatası verir

MOV AX, 0200H
MOV SS, AX
MOV SP, 1238H
MOV AX, 0AFFH
MOV BH, 11H
MOV BL, 12H
MOV CX, 01H
PUSH AX
PUSH BX
POP AX
PUSH CX
POP BX
POP CX
```

---

### 2.2. `8.pdf` (W-9) — Vize Stack Soruları ve emu8086 Temelleri

**8.pdf, Sayfa 4–6 — Vize Stack Soruları (7 Varyasyon):**
```asm
; Temel Vize Sorusu (Sayfa 4-5)
MOV AX, 0100H
MOV SS, AX
MOV SP, 1233H
MOV AX, 0AF2H
MOV CH, F1H
MOV CL, 32H
MOV BX, 01H
PUSH AX
POP AX
PUSH BX
POP BX
PUSH CX
POP CX
```

Sayfa 6'daki 7 emülatör alıştırma varyasyonu:
```asm
; Varyasyon 1         ; Varyasyon 2         ; Varyasyon 3
MOV AX, 0100H         MOV AX, 0100H         MOV AX, 0100H
MOV SS, AX            MOV SS, AX            MOV SS, AX
MOV SP, 12B3H         MOV SP, 1233H         MOV SP, 1233H
MOV AX, 0AF2H         MOV AX, 0AF2H         MOV AX, 1AF2H
MOV CH, FFH           MOV CH, F1H           MOV CH, F1H
MOV CL, 32H           MOV CL, 32H           MOV CL, 32H
MOV BX, 01H           MOV BX, 01H           MOV BX, 01H
PUSH AX               PUSH AX               PUSH AX
POP BX                POP AX                POP AX
PUSH BX               PUSH AX               PUSH BX
POP BX                POP BX                POP BX
PUSH CX               PUSH BX               PUSH BX
POP BX                POP CX                POP CX

; Varyasyon 4         ; Varyasyon 5         ; Varyasyon 6         ; Varyasyon 7
MOV AX, 0100H         MOV AX, 0100H         MOV AX, 0100H         MOV AX, 0100H
MOV SS, AX            MOV SS, AX            MOV SS, AX            MOV SS, AX
MOV SP, 1232H         MOV SP, 12B3H         MOV SP, 1235H         MOV SP, 1233H
MOV AX, 0AF2H         MOV AX, 0AF2H         MOV AX, 0AF2H         MOV AX, 1AF2H
MOV CH, F1H           MOV CH, FFH           MOV CH, F1H           MOV CH, F1H
MOV CL, 32H           MOV CL, 32H           MOV CL, 32H           MOV CL, 32H
MOV BX, 01H           MOV BX, 01H           MOV BX, 01H           MOV BX, 01H
PUSH AX               PUSH AX               PUSH AX               PUSH AX
POP AX                POP BX                POP AX                POP AX
PUSH AX               PUSH BX               PUSH AX               PUSH BX
POP BX                POP CX                POP BX                POP BX
PUSH CX               PUSH CX               PUSH BX               PUSH CX
POP CX                POP BX                POP CX                POP CX
```

**8.pdf, Sayfa 25 — `.exe` İşletim Sistemine Dönüş:**
```asm
mov ax, 4c00h
int 21h      ; (int: interruptın kısaltmasıdır)
```

**8.pdf, Sayfa 26 — Değişken ve Sabit Tanımlamaları:**
```asm
Degiskenadi DB deger ; (DB: define byte 8-bit)
Degiskenadi DW deger ; (DW: define word 16-bit)
sayi1 db 12
Sayi2 dw 15h

sayilar2 db 3 dup(8)         ; 3 tane 8 sakla dup(dublicate)
sayilar3 db 2 dup(1,2,3)     ; 1,2,3,1,2,3 sakla
sayilar4 db 1,2,4 dup(3),4   ; 1,2,3,3,3,3,4 sakla
sayilar5 db 3 dup(?)         ; 3 tane bos alan birak
sayilar6 dw 13h,124Fh,0021h  ; sayı dizisi tanimlama
metin db 'okul'
faiz equ 8                   ; faiz diye bir sabit tanimliyoruz
mov ax, faiz                 ; bu komutu kullandigimizda AX registerina faiz degiskeninin degerini atamis oluyoruz
```
*(Not: Sayfa 27'deki emu8086 ekran görüntüsünde `org 100h`, `mov ax, faiz`, `ret`, `SAYILAR3 DB 01h, 02h, 03h, ...` kodu yer almaktadır.)*

---

### 2.3. `9.pdf` (W-10) — `LEA`, `XCHG`, `INC`/`DEC`, `XLATB`, `JMP`, `LOOP` ve Dizi İşlemleri

**9.pdf, Sayfa 5 — `LEA` ve `OFFSET` Kullanımı (Word Değişken):**
```asm
org 100h
; MOV ve LEA kullanimi
LEA BX, sayi     ; sayi degiskeninin tutuldugu bellek adresi BX registerina atandi
MOV AX, [BX]     ; BX registerinin gosterdigi bellek hucresindeki degeri AX registerina atadik
MOV BP, offset sayi ; BP registerina sayi degiskeninin bellek adresini atadik
ret
sayi dw 0BCDEh
end
```

**9.pdf, Sayfa 7 — `LEA` ile Byte Dizisinin İlk Elemanı:**
```asm
org 100h
; MOV ve LEA kullanimi

LEA BX, sayilar ; sayilar dizisinin baslangic adresini SI ya attik
MOV AL, [BX]    ; BX in gosterdigi yerdeki degeri AL ye atadik yani dizinin ilk elemani
ret

sayilar db 5h,6h,7h,8h
end
```

**9.pdf, Sayfa 9 — Dizide Sonraki Elemana Erişim:**
```asm
;dizide bir sonraki adrese ulaşma:
MOV AL, [SI+1] ; SI nin gosterdigi yeri 1 arttır ordaki degeri AL ye atadik (byte tipinde olduğu için +1)
MOV AL, [SI+2] ; word tipinde olduğu için +2 yapmalısın çünkü word tipindeki her değişken 2 byte yer kaplıyor bellekte
```

**9.pdf, Sayfa 11 — `XCHG` Kullanımı (Manuel Değiş Tokuş vs. `XCHG`):**
```asm
; Sol Sütun (Geçici register ile)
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
```asm
; Sağ Sütun (XCHG ile)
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

**9.pdf, Sayfa 16 — `INC` ve `DEC` Kullanımı:**
```asm
MOV AH,5
INC AH ; AH=6 olur

MOV AH,5
DEC AH ; AH=4 olur
```

**9.pdf, Sayfa 19 — `XLATB` Kullanımı:**
```asm
ORG 100h
LEA BX, sayilar ; sayilar dizisinin baslangic adresini BX registerina atadik
MOV AL, 2 ; kacinci indise ulasmak istiyorsak onu AL register icine atiyoruz dizi indisi 0 dan baslar
XLATB ; AL = 7h
RET
sayilar db 5h,6h,7h,8h
```

**9.pdf, Sayfa 22 — `JMP` (Koşulsuz Dallanma):**
```asm
ORG 100h
MOV AL, 5

JMP atla
devam:
MOV AL,3

RET

atla:
MOV AL, 4
JMP devam

end
```

**9.pdf, Sayfa 25 — `LOOP` Kullanımı:**
```asm
org 100h
MOV AL, 5
MOV CX, 4 ; dongunun kac kez tekrar edecegini belirtiyoruz

dongu1:
  INC AL
  LOOP dongu1
ret
```

**9.pdf, Sayfa 28 — Soru: `dizi1` Elemanlarını `dizi2`ye Kopyalama:**
```asm
org 100h

;dizi1=10,12,14,16
;dizi2 dizisine bu elemanlari aktaran kod

LEA BX, dizi1 ; BX=dizi1 in baslangic adresini tuttum
LEA BP, dizi2 ; BP= dizi2 nin baslangic adresini tuttum

; MOV [BP],[BX] ; BX daki adresin gosterdigi degeri BP ya atmamiz gerekiyor
; ancak MOV bana memory,memory aktarmaya izin vermiyor
MOV CX,4 ; LOOP komutu CX te tutuyordu kac kez dongu tekrarlanacak
MOV SI,0 ; bellekteki degeri arttirmak icin kullaniyoruz

DONGU1:
MOV AL, [BX+SI]
MOV [BP+SI], AL
INC SI
LOOP DONGU1

ret

dizi1 db 10,12,14,16
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyoruz
end
```

**9.pdf, Sayfa 31 — Soru: `dizi1` Elemanlarını `dizi2`ye Tersten Aktarma:**
```asm
org 100h

;dizi1=10,12,14,16
;dizi2 dizisine bu elemanlari aktaran kod

LEA BX, dizi1 ; BX=dizi1 in baslangic adresini tuttum
LEA BP, dizi2 ; BP= dizi2 nin baslangic adresini tuttum

; MOV [BP],[BX] ; BX daki adresin gosterdigi degeri BP ya atmamiz gerekiyor
; ancak MOV bana memory,memory aktarmaya izin vermiyor
MOV CX,4 ; LOOP komutu CX te tutuyordu kac kez dongu tekrarlanacak
MOV SI,0 ; bellekteki degeri arttirmak icin kullaniyoruz
MOV DI,3
DONGU1:
MOV AL, [BX+DI]
MOV [BP+SI], AL
INC SI
DEC DI
LOOP DONGU1

ret

dizi1 db 10,12,14,16
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyorum
sayac db 0
end
```

**9.pdf, Sayfa 34 — Soru: Karakter Dizisini Tersten Aktarma:**
```asm
org 100h

LEA BX, metin ;
LEA BP, tersmetin ;

MOV CX,23 ;
MOV SI,0 ;
MOV DI,22

DONGU1:
MOV AL, [BX+DI]
MOV [BP+SI], AL
INC SI
DEC DI
LOOP DONGU1

ret

dizi1 db 10,12,14,16
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyorum

metin db "bucumleterstenyazilacak"
tersmetin db 23 dup(0)

end
```

**9.pdf, Sayfa 37 — Soru: `indisler` Dizisine Göre `XLATB` ile Aktarma (2 Alternatif Çözüm):**
```asm
; Sol Sütun (Doğrudan etiket+SI ile)
org 100h

LEA BX, dizi1
MOV CX,4
MOV SI,0
DONGU1:
MOV AL, indisler+SI ; indisler dizinin elemanlarini kullaniyorum
XLATB     ; AL de istenen deger
MOV dizi2+SI,AL ; dizi2 ye ilgili indise AL nin icindeki degeri yazar
INC SI
LOOP DONGU1

ret
dizi1 db 10,11,10,9
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyorum
indisler db 2,0,3,1

end
```
```asm
; Sağ Sütun (LEA BP, indisler ile)
org 100h

LEA BX, dizi1
LEA BP,indisler
MOV CX,4
MOV SI,0
DONGU1:
MOV AL, [BP+SI] ; indisler dizinin elemanlarini kullaniyorum
XLATB     ; AL de istenen deger
MOV [dizi2+SI],AL ; dizi2 dizisinin ilk boş degerine AL nin icindeki degeri yazar
INC SI
LOOP DONGU1

ret
dizi1 db 10,11,10,9
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyorum
indisler db 2,0,3,1

end
```

**9.pdf, Sayfa 39 (son slayt) — Soru: `dizi1` Elemanlarını 1 Arttırıp `dizi2`ye Aktarma:**
```asm
org 100h

LEA BX, dizi1
LEA BP,dizi2
MOV CX,4
MOV SI,0

DONGU1:
MOV AL, [BX+SI]
INC AL
MOV [BP+SI],AL ;
INC SI
LOOP DONGU1

ret

dizi1 db 10,11,10,9
dizi2 db 4 dup(?) ; RAM de 4 byte alan ayiriyorum

end
```

---

### 2.4. `10.pdf` (W-11) — Stack (`PUSHA/POPA`), Flaglar, Aritmetik, Mantık ve Dizi Uygulamaları

**10.pdf, Sayfa 9 — `PUSHA` / `POPA` Kullanımı:**
```asm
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

**10.pdf, Sayfa 22 — `ADD` ve Bayrak Değişimleri:**
```asm
org 100h

mov al,10
add al,20 ; al=1E

mov al,255 ; maksimum alinacak deger
add al,1 ; IF=1 zaten varsayilan geliyor
       ; CF=1 255+1=256 isaretsiz sayilarda tasma oldu
       ; ZF=1 oldu 256-256=0 islem sonucu 0 oldugundan ZF aktif oldu
       ; PF=1 1 bitlerin sayisi ciftse aktifti, 8 bitte 0 tane 1 var cift olarak goruyor PF aktif oluyor
       ; AF=1 sondaki 4 bitte tasma oldugundan AF aktif olur 1111 1111 + 0001 toplamasi

mov al,255
add al,5 ; 255+5=260-256 =4 AL de 04 bulunur

mov al,-2
add al,255 ; 255-2=253 ; AL de FD

mov ax,258
add ax,5 ; 258+5=263 ; AX 01 07

add sayi1,3 ; sayi1=253
mov bl,sayi1 ; BL=FD 253 HEX karsiligi

add [sayi1],5 ;253+5=258-256=2
mov bh,sayi1 ;BH=02 olur

ret

sayi1 db 250
```

**10.pdf, Sayfa 25 — `SUB` ve `SBB` (2 Sütun):**
```asm
; Sol Sütun (SUB)
org 100h

mov al,1
sub al,3 ; -2 256-2=254 FE olur

ret
sayi1 db 250
```
```asm
; Sağ Sütun (SUB + SBB)
org 100h

mov al,1
sub al,3 ; -2 256-2=254 FE olur
; CF=1
sbb al,1 ; FE-1-1= FC
ret
sayi1 db 250
```

**10.pdf, Sayfa 27 — `MUL` (8-bit ve 16-bit İşaretsiz Çarpma):**
```asm
org 100h

mov al,6
mov bl,2 ; ikinci carpilacak degeri baska registera atamalisiniz
mul bl   ; carpim sonucu AX te AX=000C

mov al,255
mov bl,2
mul bl ; AX=01FE olur unsigned=510

mov ax,2
mul [sayi1] ; sonucu DX AX te gorurum DX=0000 AX=0200 (unsigned= 512)

mov ax,65535 ; yani max 16-bitle ifade edebilecegim deger FFFF
mul sayi1 ; 65535*256=16776960 = 00FFFF00h DX=00FF AX=FF00

ret
sayi1 dw 256
```

**10.pdf, Sayfa 29 — `IMUL` (İşaretli Çarpma):**
```asm
org 100h

mov ax,-2
mov bx,20
imul bx ; DX=FFFF AX=FFD8 -40

ret
sayi1 dw 256
```

**10.pdf, Sayfa 32 — `DIV` ve `IDIV`:**
```asm
org 100h

mov ax,115
div [sayi1] ; sonuc AL de kalan AH da tutulur AH=0 ise tam bolunuyor

mov dx,0001h
mov ax,1200h ;00011200 sayisi 70144 decimal
mov bx,5h ; 70144/5 = 14028 sayisi HEX olarak 36CC olur (AX=36CC) Kalan=4 (DX=0004)
div bx

mov ax,-20
mov bl,10
idiv bl

ret
sayi1 db 5
```

**10.pdf, Sayfa 34 — `CBW` ve `CWD`:**
```asm
org 100h

mov al,-3 ;FD=11111101 8. biti 1 AH icindeki 8 biti de 1 yapar (1111 1111) o yuzden AH FF olur
cbw

mov ax,0
mov ax,0FF5Fh ;FF5F: 11111111 01011111 16. bit 1 oldugu icin
cwd        ;DX icini 1 ile doldurur DX=FF FF (1111 1111 1111 1111) olur

ret
sayi1 db 5
```

**10.pdf, Sayfa 35 — `AND` ile Küçükten Büyük Harfe Çevirme:**
```asm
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

**10.pdf, Sayfa 36 — `OR` ile Büyükten Küçük Harfe Çevirme:**
```asm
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

**10.pdf, Sayfa 37 — `XOR`:**
```asm
org 100h

mov bl,00100000b
xor bl,10101001b

ret
```

**10.pdf, Sayfa 38 — `NOT`:**
```asm
org 100h

mov bl,00100000b
not bl

ret
```

**10.pdf, Sayfa 39 — `TEST`:**
```asm
org 100h

mov al,10000101b
test al,00000001b ; 10000101 AND 00000001 = 00000001 ZF=0
test al,00000010b ; 10000101 AND 00000010 = 00000000 AL deki deger 0 oldugu icin ZF=1
                  ; islem sonucunda bulunan 1 bitlerinin sayisi cift oldugundan PF 1 olur

ret
```

**10.pdf, Sayfa 41 — Küp Hesaplama (`MUL` vs. `IMUL`, 2 Sütun):**
```asm
; Sol Sütun (İşaretsiz - MUL)
org 100h

MOV CX,4
MOV SI,0
MOV DI,0

dongu:

MOV AL,0
MOV BL,0
MOV AL, [sayilar+SI]
MOV BL,AL ; BX= AX
MUL BL ; AX= AX*AX
MUL BL ; AX= AX*AX*AX
MOV kup+DI,AX

INC SI
ADD DI,2

LOOP dongu

ret

sayilar db 2,4,6,3
kup dw 4 dup(?)
```
```asm
; Sağ Sütun (İşaretli - IMUL)
org 100h

MOV CX,4
MOV SI,0
MOV DI,0

dongu:

MOV AL,0
MOV BL,0
MOV AL, [sayilar+SI]
MOV BL,AL ; BX= AX
IMUL BL ; AX= AX*AX
IMUL BL ; AX= AX*AX*AX
MOV kup+DI,AX

INC SI
ADD DI,2

LOOP dongu

ret

sayilar db -2,4,6,3 ; isaretli eleman oldugunda imul kullanilir
kup dw 4 dup(?)
```

**10.pdf, Sayfa 43 — Elemanlardan İndis Değerini Çıkarma:**
```asm
org 100h

MOV CX,4
MOV SI,0
MOV DL,0

dongu:

MOV AL,0
MOV BL,0
MOV AL, [sayilar+SI]
MOV BL,DL
SUB AL,BL ; sonuc AL de
MOV fark+SI,AL

INC SI
INC DL
LOOP dongu

ret

sayilar db 2,4,6,-2
fark db 4 dup(?)
```

**10.pdf, Sayfa 45 — Cümleyi Büyük Harfe Çevirme (`AND` Maskeleme):**
```asm
org 100h

MOV CX,18
MOV SI,0

dongu:

MOV AL, [cumle+SI]
AND AL,11011111b ;maskeleme islemi
MOV buyukharf+SI,AL

INC SI

LOOP dongu

ret

cumle db 'buyukharfyazilacak'
buyukharf db 18 dup(?)
```

**10.pdf, Sayfa 47 — Son 4 Biti Maskeleme (`AND`):**
```asm
org 100h

MOV CX,4
MOV SI,0

dongu:
MOV AL, [sayilar+SI]
AND AL,00001111b
MOV sayilar2+SI,AL
INC SI
LOOP dongu

ret

sayilar db 10,20,30,40
sayilar2 db 4 dup(?)
```

**10.pdf, Sayfa 49 — Bölme İşleminden Kalanları Kaydetme (`DIV`):**
```asm
org 100h
MOV CX,4
MOV SI,0

dongu:
MOV AX,0
MOV BX,0
MOV AL, [sayilar+SI]
MOV BL, [sayilar2+SI]
DIV BL ; kalan AH icinde
MOV [kalan+SI],AH
INC SI
LOOP dongu

ret

sayilar db 10,20,30,40
sayilar2 db 3,4,7,6
kalan db 4 dup(?)
```

**10.pdf, Sayfa 51 — Stack Üzerinden Byte Ayırma (3 Alternatif Çözüm):**
```asm
; Sol Sütun (Doğrudan Immediate PUSH + Döngü)
org 100h

PUSH 0BCDEh
PUSH 0AB03h

MOV CX,2
MOV SI,0

dongu:
POP AX
MOV buyuk+SI,AH
MOV kucuk+SI,AL
INC SI

LOOP dongu

ret

buyuk db 2 dup(?)
kucuk db 2 dup(?)
```
```asm
; Orta Sütun (Değişken PUSH + Döngü)
org 100h
MOV AX,veri1
PUSH AX
MOV AX,veri2
PUSH AX

MOV CX,2
MOV SI,0

; dongulu kullanim
dongu:
POP AX
MOV buyuk+SI,AH
MOV kucuk+SI,AL
INC SI
LOOP dongu

ret

veri1 dw 0BCDEh
veri2 dw 0AB03h
buyuk db 2 dup(?)
kucuk db 2 dup(?)
```
```asm
; Sağ Sütun (Döngüsüz)
org 100h
MOV AX,veri1
PUSH AX
MOV AX,veri2
PUSH AX

; dongusuz yapmak istersem
POP AX
MOV buyuk[0],AH
MOV kucuk[0],AL

POP AX
MOV buyuk[1],AH
MOV kucuk[1],AL

ret

veri1 dw 0BCDEh
veri2 dw 0AB03h
buyuk db 2 dup(?)
kucuk db 2 dup(?)
```

---

### 2.5. `11.pdf` (W-12) — Koşullu/Koşulsuz Dallanmalar, Döngüler, Shift/Rotate ve Uygulamalar

**11.pdf, Sayfa 7 — Koşulsuz Dallanma (`JMP`):**
```asm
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

**11.pdf, Sayfa 10 — `CMP` ve Dallanma Sınırı (`JE`, 256 byte boşluk):**
```asm
org 100h

MOV AX,2025h
MOV BX,2025h

CMP AX,BX
JE label1 ; 127 byte ileri 128 byte geri gidebiliriz

MOV AX,05h
db 256 dup(0); 256 byte bosluk birakiyoruz

label1:
MOV AX,02F3h

ret
```

**11.pdf, Sayfa 13 — Tek Opcode Eşdeğerleri (`JNB` / `JAE` / `JNC`):**
```asm
org 100h

mov al,5
mov bl,8
;JNC b ; Short Jump if Carry flag is set to 0
cmp al,bl
JNB b ; Short Jump if first operand is Not Below second operand
JAE b ; Short Jump if first operand is Above or Equal to second operand

b:
MOV BX,2205h

ret
sayi db 12
```

**11.pdf, Sayfa 16 — Tek Bayrağı Kontrol Eden Dallanma (`JNZ`):**
```asm
org 100h

mov al,5
mov bl,8

JNZ c ; ZF=0 ise c ye dallanir, ZF degistirildiginde asagidaki komut isler
JMP b

c:
MOV BX,3131h

;JZ b

db 256 dup(0)

b:
MOV BX,2205h

ret
```

**11.pdf, Sayfa 18 — İşaretli Sayılar İçin Dallanma (`JL`, `JG`):**
```asm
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

**11.pdf, Sayfa 20 — İşaretsiz Sayılar / Karakter Karşılaştırma (`JE`):**
```asm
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

**11.pdf, Sayfa 22 — Döngü Komutu (`LOOPNZ`):**
```asm
org 100h

MOV AL,2
MOV AH,2
MOV BL,1

SUB AL,AH ; zf=1

dongu1:    ; zf=1 durumuna gecince bu dongu calismamali
INC BL
SUB AH,BL
loopnz dongu1

ret
```

**11.pdf, Sayfa 28 — Soru 1: 1 Bitlerinin Sayısını Bulma (`SHR` + `JC`):**
```asm
org 100h

MOV CX,8
MOV AL, sayi

dongu:
JCXZ bitir
SHR AL,1 ; CF eger 1 se
JC birarttir
LOOP dongu

birarttir:
DEC CX
INC birsayisi
JMP dongu

bitir:
ret

sayi db 11001000b
birsayisi db 0
```

**11.pdf, Sayfa 30 — Soru 2: `LOOP` Kullanmadan Dizi Elemanlarını +2 Arttırma (`DEC CX` + `JCXZ`):**
```asm
org 100h

MOV CX,4
MOV SI,0

dongu:
add [sayilar+SI],2
INC SI
DEC CX ; CX degerini azaltmazsaniz sonsuz donguye girer
JCXZ bitir ;CX=0 oldugunda bitir etiketine gider
JMP dongu

bitir:

ret

sayilar db 2,5,4,-9
```

**11.pdf, Sayfa 32 — Soru 3: İşaretsiz Toplamada Taşma Kontrolü (`JC`):**
```asm
org 100h

MOV AL,0F2h
MOV BL,0DEh

ADD AL,BL
JC elde   ;CF=1 yani tasma var bu durumda elde etiketine gider
JMP bitir

elde:
MOV tasma,1
MOV CL,tasma
JMP bitir

bitir:
ret

tasma db 0
```

**11.pdf, Sayfa 34 — Soru 4: Negatif ve Pozitif Sayıları Ayırma (`CMP` + `JL`):**
```asm
org 100h

MOV CX,6
MOV SI,0
MOV DI,0
MOV BP,0

dongu:
JCXZ bitir         ; CX=0 sifirlandi mi kontrol ediliyor
MOV BL,[sayilar+SI]
CMP BL,0
JL negatifetiket   ; eger BL 0 dan kucukse negatif etiketine git
JMP pozitifetiket
LOOP dongu
JMP bitir

negatifetiket:
INC SI
DEC CX
MOV [negatif+DI],BL
INC DI
JMP dongu

pozitifetiket:
INC SI
DEC CX
MOV [pozitif+BP],BL
INC BP
JMP dongu

bitir:
ret

sayilar db -12,5,-6,9,-13,8
negatif db 6 dup(?)
pozitif db 6 dup(?)
```

**11.pdf, Sayfa 36 — Soru 5: İki Kelimeyi Harf Harf Karşılaştırma:**
```asm
org 100h

MOV CX,8
MOV SI,0

dongu:
JCXZ bitir
MOV AL,[kelime1+SI]
CMP [kelime2+SI],AL
JE ayni
INC SI
LOOP dongu
JMP bitir

ayni:
INC SI
DEC CX
INC aynikontrol
JCXZ kontroldegistir
JMP dongu

kontroldegistir:
MOV kontrol,1
JCXZ bitir
JMP dongu

bitir:
ret

kelime1 db 'bukelime'
kelime2 db 'bukelimE'
kontrol db 0
aynikontrol db 0
```

**11.pdf, Sayfa 38 — Soru 6: Bitleri `SHR` + `STC`/`CLC` + `RCR` ile Aktarma:**
```asm
org 100h
MOV CX,8
MOV AL, sayi
MOV SI,7

dongu:
JCXZ bitir
SHR AL,1 ; 8. biti CF de

JC bir ; CF=1 ise 1 etiketi
JMP sifir ; CF=0 ise sifir etiketi
LOOP dongu

bir:
DEC CX
STC         ; CF=1 oldu
RCR sayi3,1

DEC SI
JMP dongu

sifir:
DEC CX
CLC ; CF=0
RCR sayi3,1
DEC SI
JMP dongu

bitir:

ret
sayi db 11001000b
sayi3 db 00000000b
```
*(Not: Slayttaki soru metninde `11001001b` ve `sayi2` yazsa da kod bloğunda `sayi db 11001000b` ve `sayi3 db 00000000b` tanımlanmıştır.)*

---

### 2.6. `12.pdf` (W-13) — Segmentler, String Komutları, Prosedürler (`PROC`) ve Makrolar (`MACRO`)

**12.pdf, Sayfa 7 — `.com` Dosyasında `DS` ve `ES`:**
```asm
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

**12.pdf, Sayfa 8 — `.exe` Dosyasında Tek Segment (`DS = ES = data`):**
```asm
; multi-segment executable file template.

data segment
  ; veri tanimlamalar data segmentte yapilir
  sayi1 db 5
  sayi2 db 4
  sayi3 db 3
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax ; DS ve ES ayni yeri gosterecek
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

**12.pdf, Sayfa 9 — `.exe` Dosyasında Ayrı `data` ve `extra` Segmentleri:**
```asm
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
  dw 128 dup(0)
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

**12.pdf, Sayfa 11 — `MOVSB` Döngüsü:**
```asm
data segment ;DS:SI
  kaynak db 1,2,3,4
ends

extra segment ; ES:DI
  hedef db 4 dup(0)
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   cld ; df=0
   mov cx,4
   lea SI,kaynak
   lea DI,hedef

   dongu:
   movsb ; SI ve DI otomatik olarak artar
   loop dongu

   mov ax, 4c00h ; exit to operating system.
   int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 14 — `LODSB` Döngüsü:**
```asm
data segment ;DS:SI
  kaynak db 1,2,3,4
ends

extra segment ; ES:DI
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   cld ; df=0
   mov cx,4
   lea SI,kaynak

   dongu:
   lodsb ; SI otomatik olarak artar
   loop dongu

   mov ax, 4c00h ; exit to operating system.
   int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 17 — `STOSB` Döngüsü:**
```asm
data segment ;DS:SI
ends

extra segment ; ES:DI
  hedef db 4 dup(0)
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   cld ; df=0
   mov cx,4
   lea DI,hedef

   dongu:
   mov al,cl
   stosb ; DI otomatik olarak artar
   loop dongu

   mov ax, 4c00h ; exit to operating system.
   int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 25 — `REP MOVSB` Kullanımı:**
```asm
data segment ;DS:SI
  kaynak db 1,2,3,4
ends

extra segment ; ES:DI
  hedef db 4 dup(0)
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   cld ; df=0
   mov cx,4
   rep movsb

   mov ax, 4c00h ; exit to operating system.
   int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 27 — Soru 1: Metni Boşluk Karakterine Göre İkiye Ayırma (2 Versiyon):**
```asm
; Sol Sütun (ES = data)
data segment ;DS:SI
  metin db 'mikroislemciler dersi'
  metin1 db 15 dup(0)
  metin2 db 15 dup(0)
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

   cld ; df=0
   mov cx,21
   lea SI,metin
   lea DI,metin1
   mov bl, 20h ; bl de bosluk karakterinin hex degeri var

   dongu:
   movsb ; DS:[SI] icindeki veriyi ES:[DI] icine aktarir
   cmp [SI],bl
   JE ikinci
   DEC CX
   jmp dongu

   ikinci:
   DEC CX ; JE ikinci ye atladiktan sonra CX in azalmasi gerekir
   DEC CX ; boslugu yazmadigimiz icin CX azaliyor
   inc SI ; bosluktan sonraki karakteri aliyoruz
   lea DI,metin2
   rep movsb
   jmp bitir

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```
```asm
; Sağ Sütun (Ayrı extra segment)
data segment ;DS:SI
  metin db 'mikroislemciler dersi'
ends

extra segment
  metin1 db 20 dup(0)
  metin2 db 20 dup(0)
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   cld ; df=0
   mov cx,21
   lea SI,metin
   lea DI,metin1
   mov bl, 20h ; bl de bosluk karakterinin hex degeri var

   dongu:
   movsb ; DS:[SI] icindeki veriyi ES:[DI] icine aktarir
   cmp [SI],bl
   JE ikinci
   DEC CX
   jmp dongu

   ikinci:
   DEC CX ; JE ikinci ye atladiktan sonra CX in azalmasi gerekir
   DEC CX ; boslugu yazmadigimiz icin CX azaliyor
   inc SI ; bosluktan sonraki karakteri aliyoruz
   lea DI,metin2
   rep movsb
   jmp bitir

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 29 — Soru 2: `SCASB` ile Dizide Değer Sayma:**
```asm
data segment ;DS:SI
   ara db 0
ends

extra segment ; ES:[DI]
   sayi db 2,3,3,9
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   lea DI,sayi
   mov al,3 ; 3 sayisini arayalim
   mov cx,4

   dongu:
   JCXZ bitir
   SCASb ; AL ile ES:[DI] karsilastiriyor
   JE ayni
   DEC CX
   JMP dongu

   ayni:
   DEC CX
   inc ara
   jmp dongu

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 32 — Soru 3: Boşluk Sayma (`SCASB` — Fonksiyonsuz vs. `boslukbul PROC`):**
```asm
; Sol Sütun (; fonksiyonsuz)
data segment ;DS:SI
   bosluksayisi db 0
ends

extra segment ; ES:[DI]
   metin db 'bu dizi icindeki bosluklari bulun'
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   lea DI,metin
   mov al,20h ; bosluk karakteri hex degeri mov al," " yazabilirsiniz
   mov cx,33

   dongu:
   JCXZ bitir
   SCASb ; AL ile ES:[DI] karsilastiriyor
   JE bosluk
   DEC CX
   JMP dongu

   bosluk:
   DEC CX
   inc bosluksayisi
   jmp dongu

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.
ends

end start ; set entry point and stop the assembler.
```
```asm
; Sağ Sütun (Prosedürlü - boslukbul PROC)
data segment ;DS:SI
  bosluksayisi db 0
ends

extra segment ; ES:[DI]
  metin db 'bu dizi icindeki bosluklari bulun'
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   lea DI,metin
   mov al,20h ; bosluk karakteri hex degeri mov al," " yazabilirsiniz
   mov cx,33

   call boslukbul

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.

boslukbul proc
   dongu:
   JCXZ geri
   SCASb ; AL ile ES:[DI] karsilastiriyor
   JE bosluk
   DEC CX
   JMP dongu

   bosluk:
   DEC CX
   inc bosluksayisi
   jmp dongu

   geri:
   ret
boslukbul endp

ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 34 — Soru 4: `CMPSB` ve `karsilastir PROC` ile İki Diziyi Karşılaştırma:**
```asm
data segment ;DS:SI
  metin1 db 'bir dizi'
  ayni db 0
ends

extra segment ; ES:[DI]
  metin2 db 'bir Dizi'
ends

stack segment
  dw 128 dup(0)
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

   lea SI,metin1
   lea DI,metin2
   mov cx,8

   call karsilastir

bitir:
mov ax, 4c00h ; exit to operating system.
int 21h       ; exit to operating system.

karsilastir proc
   dongu:
   JCXZ geri
   CMPSB ; DS:[SI] ile ES:[DI] karsilastiriyor
   JE aynibul
   DEC CX
   JMP dongu

   aynibul:
   DEC CX
   inc ayni
   jmp dongu

   geri:
   ret
karsilastir endp

ends

end start ; set entry point and stop the assembler.
```

**12.pdf, Sayfa 35 — Parametreli Makro Örneği (`MACRO ... ENDM`):**
```asm
M1 MACRO sayi1,sayi2
   MOV AX,sayi1
   MOV BX,sayi2
ENDM

org 100h

MOV CX,1234H
M1 2,6
M1 8,CX

ret
```

**12.pdf, Sayfa 37 — `LOCAL` Etiketli Makro Örneği:**
```asm
M1 MACRO

LOCAL tag1,tag2

  CMP AX,8
  JE tag1
  CMP AX,4
  JE tag2

tag1:
  DEC AX

tag2:
  INC AX

ENDM

org 100h

M1
M1

ret
```

**12.pdf, Sayfa 39 — Soru 5: Makro Yardımıyla Dizi Kopyalama (`MOVSB`):**
```asm
; multi-segment executable file template.

data segment ;DS:[SI]
  kaynak db 2,1,4,-9
ends

stack segment
  dw 128 dup(0)
ends

extra segment ;ES:[DI]
  hedef db 4 dup(0)
ends

M1 MACRO
   MOVSB
ENDM

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

  ; add your code here

  lea SI, kaynak
  lea DI, hedef
  MOV CX,4

  dongu:
  M1
  loop dongu

  mov ax, 4c00h ; exit to operating system.
  int 21h
ends

end start ; set entry point and stop the assembler.
```

---

### 2.7. `13.pdf` (W-14) — BIOS Kesmeleri (`INT 10h`, `INT 16h`) ve MS-DOS Kesmeleri (`INT 21h` Ekran/Tarih/Dosya Sistemi)

**13.pdf, Sayfa 13 — BIOS Video Kesmeleri (`INT 10h`: `00h`, `02h`, `03h`, `05h`):**
```asm
org 100h

mov ah,00h ; video modu ayarlama
mov al, 00h
;mov al, 03h
;mov al, 13h
int 10h

mov ah,02h ; imlec pozisyonunu ayarlama
mov dh, 13h ;satir
mov dl, 45h ;sutun
mov bh, 0
int 10h

mov ah,03h ; imlec pozisyonunu okuma
; bu durumda imlecin pozisyonunu DH: satir DL:sutun
int 10h

mov ah,05h ; aktif sayfayi secme
mov al,1
int 10h

ret
```

**13.pdf, Sayfa 16 — Soru 1: Karakter Dizisini İmleç İlerletmeli Olarak Ekrana Yazdırma:**
```asm
org 100h

lea SI,metin
mov CX, sayac-offset metin

dongu:
PUSH CX ; metin icinde kac kez donecegimizi tutuyoruz

mov AH,0Ah ; imlec karakter yazma
MOV AL,[SI]
MOV BH,0
MOV CX,1 ; karakteri 1 kez yazdirma
INC SI
int 10h

MOV AH,03h ; imlec pozisyonunu okuma
int 10h ; DH satir DL sutun degeri var

MOV AH,02h ; imlec pozisyonunu ayarlama
INC DL ; yan yana yazacagi icin DL degerini arttirmak gerekiyor imleci saga kaydirarak yazdiriyoruz
int 10h

POP CX
loop dongu

ret

metin db "ekranayazdirma"
sayac db 0
```

**13.pdf, Sayfa 18 — BIOS Klavye Kesmesi (`INT 16h` `AH=00h` ve `AH=01h`, 2 Sütun):**
```asm
; Sol Sütun (AH=00h - Beklemeli okuma)
org 100h

don:
MOV AH,00h
int 16h
jmp don

ret
```
```asm
; Sağ Sütun (AH=01h - Tampon kontrolü, ZF=1 ise boş)
org 100h ; ZF=1 aktifken tamponda veri yok demek

don:
MOV AH,01h
int 16h
jmp don

ret
```

**13.pdf, Sayfa 20 — Soru 2: Klavyeden 7 Karakter Okuyup Ekrana Yazdırma:**
```asm
org 100h

MOV CX,7

don:
PUSH CX
MOV AH,00h
int 16h ; klavyeden veri al

MOV AH,0Ah ; imlec karakter yazma
MOV BH,0   ; AL de karakter gorunecek
MOV CX,1   ; karakteri 1 kez yazsin
int 10h

MOV AH,03h ; imlec pozisyon okuma
int 10h    ; DL de sutun degeri var

MOV AH, 02h ; imlec pozisyon ayarlama
INC DL
int 10h

POP CX
loop don

ret
```

**13.pdf, Sayfa 21 — BIOS `INT 10h` Teletype (`0Eh`) ve String Yazdırma (`13h`):**
```asm
; 1. Örnek: AH=0Eh
org 100h

MOV AH,0Eh
MOV AL,'A' ; ekrana A karakterinin yazilmasi
int 10h

ret
```
```asm
; 2. Örnek: AH=13h
org 100h

MOV AH, 13h
MOV CX, sayac-offset mesaj
MOV AL,0
MOV BH,0
MOV DH,0
MOV DL,0
MOV BP,offset mesaj
MOV BL,11110000b ;
int 10h

ret

mesaj db "yeni dizi"
sayac db 0
```

**13.pdf, Sayfa 25 — MS-DOS `INT 21h / AH=09h` String Yazdırma:**
```asm
org 100h

MOV DX, offset msg
MOV AH,09h
int 21h ; kesme numarasi

ret

msg db 'hello world$'
msglen db 0
```

**13.pdf, Sayfa 26 — MS-DOS `INT 21h / AH=2Ah` Sistem Tarihini Alma:**
```asm
org 100h

MOV AH,2Ah
int 21h

; CX=YIL DH=AY DL=GUN (1-31)
; AL=HAFTA GUNU (00H:PAZAR)

ret
```

**13.pdf, Sayfa 29 — DOS Varsayılan Sürücü Ayarlama (`0Eh`) ve Alma (`19h`):**
```asm
org 100h

; varsayilan surucu ayarlama
MOV AH,0Eh
MOV DL,2 ; C:\ ayarlandi
int 21h

; varsayilan surucu alma
mov ah,19h
int 21h ; AL de surucu adi olacak (0=A , 1=B , 2=C ..)

ret
```

**13.pdf, Sayfa 30 — Klasör Oluşturma (`INT 21h / AH=39h`):**
```asm
org 100h

; klasor olusturma
LEA DX, klasoradi
MOV AH,39h
int 21h

ret
; C:\emu8086\vdrive\C\mydir icinde olusacak klasor1 adli klasor
klasoradi db 'C:\klasor1',0 ; burada varsayılan surucu olarak C ayarlasak bile C:\ yazmayip klasor1 yazarsaniz MyBuild altina ekler
```

**13.pdf, Sayfa 31 — Klasör Silme (`INT 21h / AH=3Ah`):**
```asm
org 100h

; klasor silme
LEA DX, klasoradi
MOV AH,3Ah
int 21h

ret
; C:\emu8086\vdrive\C\mydir icindeki klasor1 adli klasor silinir
klasoradi db 'C:\klasor1',0 ; klasor silinmesi icin klasorun ici bos olmali
```

**13.pdf, Sayfa 32 — Geçerli Dizin Alma (`INT 21h / AH=47h`):**
```asm
org 100h

; gecerli dizin alma
LEA SI, gecerlidizin
MOV DL,00h ;00: varsayilan 01:A, 02:B, 03:C
MOV AH,47h
int 21h

ret
gecerlidizin db 64 dup(0)

end
```

**13.pdf, Sayfa 33 — Sürücüler İçin Geçerli Dizin Ayarlama (`3Bh`) ve Okuma (`47h`):**
```asm
org 100h

; varsayilan surucu ayarlama
MOV AH,0Eh
MOV DL,0 ; A ayarladik B olarak degistirirsek varsayilan surucu B ayarladigimiz icin dosyayolu: klasor2 olur
int 21h

; A icin gecerli dizin ayarlama
LEA DX, varsdizinA
MOV AH,3Bh
int 21h

; B icin gecerli dizin ayarlama
LEA DX, varsdizinB
MOV AH,3Bh
int 21h

; varsayilan surucudeki gecerli dizin alma
LEA SI, dosyayolu
MOV DL,00h ;00: varsayilan 01:A, 02:B, 03:C ; varsayilan surucu A ayarladigimiz icin dosyayolu: klasor1 olur
MOV AH,47h
int 21h

ret

dosyayolu db 64 dup(0)
varsdizinA db 'A:\klasor1',0
varsdizinB db 'B:\klasor2',0

end
```

**13.pdf, Sayfa 34 — Dosya Oluşturma (`3Ch`) ve Dosya Silme (`41h`, 2 Ayrı Program):**
```asm
; Dosya oluşturma
org 100h

;dosya olusturma
LEA DX, dosyaadi
MOV CX,0
MOV AH,3Ch
int 21h

ret
dosyaadi db 'dosyam.txt',0 ;C:\emu8086\MyBuild
end
```
```asm
; Dosya silme
org 100h

;dosya silme
LEA DX, dosyaadi
MOV CX,0
MOV AH,41h
int 21h

ret
dosyaadi db 'dosyam.txt',0 ;C:\emu8086\MyBuild
end
```

**13.pdf, Sayfa 36 — File Handle ile Dosya Oluşturma (`3Ch`), Kapatma (`3Eh`) ve Silme (`41h`):**
```asm
org 100h

;dosya olusturma
LEA dx,dosyaadi
MOV CX,0
MOV AH,3Ch
int 21h
MOV [fileHandle],AX

; dosya kapatma
MOV AH,3Eh
MOV BX,[fileHandle]
int 21h

;dosya silme
LEA DX, dosyaadi
MOV AH,41h
int 21h

ret
dosyaadi db 'dosyam.txt',0 ;C:\emu8086\MyBuild
fileHandle dw ? ; dosya taniticisi

end
```

**13.pdf, Sayfa 37 — Dosyaya Yazma (`40h`), İşaretçi Konumlandırma (`42h`), Okuma (`3Fh`) ve Kapatma (`3Eh`):**
```asm
org 100h

;dosya olusturma
LEA dx,dosyaadi
MOV CX,0
MOV AH,3Ch
int 21h
mov [fileHandle],AX

; dosya yazma
mov bx, [fileHandle]
mov dx, offset data
MOV CX,sonraki-offset data ; $ - offset data
MOV AH,40h
int 21h

mov al,0
mov bx, [fileHandle]
mov cx,0
mov dx,5 ; isaretciyi 5 byte ilerleterek baslatiriz
mov ah,42h
int 21h

; dosyadan oku
mov bx, [fileHandle]
mov dx,offset buffer
MOV CX,4
MOV AH,3fh
int 21h

; dosya kapatma
MOV AH,3Eh
MOV BX,[fileHandle]
int 21h

ret
dosyaadi db 'dosyam.txt',0 ;C:\emu8086\MyBuild
fileHandle dw ? ; dosya taniticisi
data db 'merhaba dosya'
sonraki db 0
buffer db 4 dup (' ')

end
```

**13.pdf, Sayfa 39 — Dosya Taşıma / Yeniden Adlandırma (`INT 21h / AH=56h`):**
```asm
data segment
 first db 'C:\klasor1\dosyam.txt',0
 ;first db 'C:\klasor1\dosyam.txt',0
ends

extra segment
 new db 'C:\klasor2\dosyam.txt',0
 ;new db 'C:\klasor1\dosyam2.txt',0
ends

code segment
start:
; set segment registers:
   mov ax, data
   mov ds, ax
   mov ax, extra
   mov es, ax

;dosya tasima
LEA DX, first
LEA DI, new
MOV AH,56h
int 21h

  mov ax, 4c00h ; exit to operating system.
  int 21h
ends

end start ; set entry point and stop the assembler.
```

---

### 2.8. `Take Home Exams Template-Mikroislemciler.zip` İçeriği

Arşivde iki dosya bulunur (`main.tex` ve `homework.cls`). 8086 Assembly kodu içermez; öğrencilerin ödev/sınav raporlarını hazırlayacağı LaTeX şablonudur:

- `main.tex`: `\documentclass{homework}` sınıfını yükler, `\hwname`, `\hwemail`, `\hwtype{\break \break Take Home Exams 1-2}`, `\hwclass{MUH427 MİKROİŞLEMCİLER}` tanımlarını ve `\question*{Soru 1}`, `\question*{Soru 2}`, `\question` bloklarını içerir.
- `homework.cls`: `2014/12/16` tarihli standart ödev sınıfı (`listings`, `graphicx`, `fancyhdr`, `alphaparts`, `arabicparts`, `answerbox` ortamlarını sağlar).

---

## 3. Ödev, Lab ve Uygulama Soru İfadeleri (Birebir)

### 3.1. `mps_odev1.pdf` (ÖDEV-1 Tam Metin)

> **ÖDEV 1**
> 8 bitlik veri yolu ve 16 bitlik adres yolu olan bir mikroişlemcili sisteminde, 8K\*8’lik RAM ve ROM lojikleri kullanarak 24K\*8’lik RAM belleği ve 16K\*8’lik ROM belleği tasarlanacaktır. Oku/Yaz belleğin başlangıç adresi `$0000`, salt oku belleğin başlangıç adresi ise `$8000`’dir.
>
> **ÖDEV:** Böyle bir sistem için gerekli olan kod çözücü yapısı nasıl olmalıdır?
>
> - Sistemin bellek haritası ders sırasında çizilmişti bu harita üzerinden sistem için gerekli olan kod çözücü devresini çizmeniz beklenmektedir.
> - Tasarladığınız kod çözücü devresini çizip, doğruluk tablosunu da oluşturmanız istenmektedir.
> - Ödevleri grup halinde yapabilirsiniz.
> - Önemli Not: İnternet üzerinden bulunmuş çözümler kesinlikle kabul edilmemektedir. Kendi özgün tasarımınızı (optimum devre tasarımı) yapmanız beklenmektedir.
> - Ödevin son teslim tarihi 17.11.2020 saat 17:00’dır, belirtilen tarih ve saatten sonra gönderilen ödevler kabul edilmemektedir.
> - LaTeX formatında sizinle paylaştığım şablonu kullanarak oluşturduğunuz `.pdf` dökümanını sisteme yüklemeniz gerekmektedir.
> - Ödevinizi sisteme yüklerken her grup tek bir dosya yüklemelidir. Dökümanı `grupno_ogretimno.pdf` (`grup1_1ogretim.pdf` veya `grup5_2ogretim` gibi) şeklinde adlandırmalısınız.

*(Not: Bu ödev problemi `6.pdf` sayfa 8–12'de de birebir derste işlenmiştir.)*

### 3.2. `8.pdf` Vize Teorik ve Bellek Tasarımı Soruları

- **Teorik Sorular (`8.pdf`, s.3):**
  1. Bir mikroişlemcinin çalışma mantığını (içinde bulunması gereken bileşenler, diğer birimlerle nasıl haberleştiği) kısa ve anlaşılır cümlelerle açıklayınız.
  2. Flip-floplar mikroişlemciler için neden önemlidir?
  3. Komut seti ve belleği kullanım açısından mikroişlemciler nasıl sınıflandırılır, aradaki farkları kısaca anlatınız.
  4. Mikroişlemciler içindeki transistörlerin sayısının artması ne avantaj sağlar?
  5. 8086 mikroişlemcisi ve bileşenleri düşünüldüğünde, bu mikroişlemcinin avantaj ve dezavantajlarını yazınız.
  6. Mikrokod nedir? Neden ihtiyaç vardır ve nerede saklanır kısaca açıklayınız?
- **Bellek Tasarımı Vize Soruları (`8.pdf`, s.7–8):** 4K×8 veya 8K×8 RAM/ROM blokları ile `$000F`, `$001D`, `$00FC`, `$00F6`, `$001E`, `$00F2`, `$00F0`, `$000B` gibi sıfır-hizalı olmayan (non-aligned) başlangıç adreslerinden başlayan 12K/20K/24K RAM ve 32K ROM adres aralıkları hesaplama soruları.

### 3.3. `9.pdf` – `13.pdf` emu8086 Uygulama Soruları (Tam Liste)

| Kaynak | Soru No | Birebir Soru Metni |
|---|---|---|
| `9.pdf` s.27 | — | `Soru: dizi1 dizisindeki elemanları dizi2 dizisine aktaran 8086 assembly kodunu yazınız?` (`dizi1=10,12,14,16`) |
| `9.pdf` s.30 | — | `Soru: dizi1 dizisindeki elemanları dizi2 dizisine tersten aktaran 8086 assembly kodunu yazınız?` (`dizi1=10,12,14,16` -> `16,14,12,10`) |
| `9.pdf` s.33 | — | `Soru: metin karakter dizisindeki elemanları tersmetin dizisine tersten aktaran 8086 assembly kodunu yazınız?` (`metin="bucumleterstenyazilacak"`) |
| `9.pdf` s.36 | — | `Soru: dizi1 dizisindeki elemanları indisler dizisindeki indis değerleri dikkate alınarak hedef dizisine aktaran 8086 assembly kodunu yazınız?` (`dizi1=10,11,10,9`, `indisler=2,0,3,1`, `hedef=10,10,9,11`) |
| `9.pdf` s.38 | — | `Soru: dizi1 dizisindeki elemanların değerlerini 1 arttırarak dizi2 dizisine aktaran 8086 assembly kodunu yazınız?` |
| `10.pdf` s.40 | — | `SORU: İşaretsiz sayilar= 2,4,6,3 dizisindeki elemanların her birinin küpünü alan ve bu elemanları kup dizisine (word tipinde) yazdıran 8086 Assembly kodunu yazınız` |
| `10.pdf` s.42 | — | `SORU: sayilar= 2,4,6,-2 dizisindeki elemanların her birinin indis değerlerini elemandan çıkararak sonucu fark dizisine yazan 8086 Assembly kodunu yazınız` |
| `10.pdf` s.44 | — | `SORU: cumle='buyukharfyazilacak' dizisindeki tüm elemanları büyük harfe çevirip bunu buyukharf dizisine aktaran 8086 Assembly kodunu yazınız` |
| `10.pdf` s.46 | — | `SORU: sayilar= 10,20,30,40 dizisindeki elemanların her birinin sadece son 4 bitindeki değerleri alıp bunları sayilar2 dizisine yazan 8086 Assembly kodunu yazınız` |
| `10.pdf` s.48 | — | `SORU: sayilar= 10,20,30,40 dizisindeki elemanları sayilar2= 3,4,7,6 dizisindeki sayılara bölen ve sadece kalanları kalan dizisine yazan 8086 Assembly kodunu yazınız` |
| `10.pdf` s.50 | — | `SORU: Stack üzerine veri1=BCDEh, veri2=AB03h değerlerini yazın. Daha sonra bu verileri AX registerına çekip veri1 ve veri2 nin düşük değerlikli 8-bitini dusuk dizisine, yüksek değerlikli 8-bitini yuksek dizisine yazınız.` |
| `11.pdf` s.27 | SORU 1 | `SORU1: sayi=11001000b içindeki '1' bitlerinin sayısını bulan ve bu sayıyı birsayisi değişkeninde saklayan 8086 Assembly kodunu yazınız` |
| `11.pdf` s.29 | SORU 2 | `SORU2: sayilar=2,5,4,-9 dizisindeki her bir elemanın değerini 2 arttıran programı loop döngüsü kullanmadan 8086 Assembly kodunu yazınız` |
| `11.pdf` s.31 | SORU 3 | `SORU3: 8-bitlik işaretsiz iki sayının toplanması sonucunda eğer taşma varsa tasma değişkeninin değeri 1 yapılsın diğer durumda 0 olsun 8086 Assembly kodunu yazınız` |
| `11.pdf` s.33 | SORU 4 | `SORU4: sayilar=-12,5,-6,9,-13,8 dizisindeki negatif sayıları negatif, pozitif sayıları pozitif dizisine atan 8086 Assembly kodunu yazınız` |
| `11.pdf` s.35 | SORU 5 | `SORU5: kelime1=bukelime kelime2=bukelimE. kelime1 ve kelime2 değişkenlerini harf harf kontrol eden bu iki kelime birbiriyle aynıysa kontrol değişkenini 1 yapan diğer durumda 0 yapan, ayrıca aynı olan harf sayisini aynikontrol değişkeninde tutan 8086 Assembly kodunu yazınız` |
| `11.pdf` s.37 | SORU 6 | `SORU6: sayi=11001001b sayısını 8-bitini sayi2 dizisine aktaran 8086 Assembly kodunu yazınız` |
| `12.pdf` s.26 | SORU 1 | `SORU 1: metin db 'mikroislemciler dersi' metnini boşluk karakterine göre ikiye ayıran birinci parçayı 'metin1' değişkenine ikinci parçayı 'metin2' değişkenine atayan 8086 Assembly kodunu yazınız` |
| `12.pdf` s.28 | SORU 2 | `SORU 2: sayi db 2,3,3,9 dizisinde AL registerı içinde bulunan değeri (AL=3) arayan ve bu degerin dizi içinde kaç kez geçtiğini 'ara' değişkenine yazan programı dizi komutları kullanarak 8086 Assembly kodunu yazınız` |
| `12.pdf` s.31 | SORU 3 | `SORU 3: metin db 'bu dizi icindeki bosluklari bulun' dizisindeki boşluk karakterlerinin sayisini boslukbul fonksiyonu ile bulup bosluksayisi değişkenine bu sayıyı atan 8086 Assembly kodunu yazınız` |
| `12.pdf` s.33 | SORU 4 | `SORU 4: metin1 db 'bir dizi' ve metin2 db 'bir Dizi' dizileri 'karsilastir' fonksiyonuyla karşılaştırıp aynı elemanların sayısını 'ayni' değişkeninde tutan 8086 Assembly kodunu yazınız` |
| `12.pdf` s.38 | SORU 5 | `SORU 5: kaynak db -2,1,4,-9 dizisini hedef dizisine makro yardımıyla kopyalayan 8086 Assembly kodunu yazınız` |
| `13.pdf` s.15 | SORU 1 | `SORU1: metin db 'ekranayazdirma' dizisindeki elemanları tek tek ekrana yan yana olacak şekilde yazdıran 8086 Assembly kodunu yazınız` (1. İmleç karakter yazma, 2. İmleç pozisyonu okuma, 3. İmleç pozisyonu ayarlama) |
| `13.pdf` s.19 | SORU 2 | `SORU2: Kullanıcıdan alacağı 7 karakteri ekrana yazdıran 8086 Assembly kodunu yazınız` (1. Klavyeden karakter okuma, 2. İmleç karakter yazma, 3. İmleç pozisyonu okuma, 4. İmleç pozisyonu ayarlama) |

---

## 4. Kesmeler, Makrolar, Prosedürler, Yığın ve Sanal Aygıtlar

### 4.1. Kullanılan Kesmeler (`INT`)

`13.pdf` (W-14) ve `8.pdf`–`12.pdf` boyunca öğretilen tüm yazılım kesmeleri:

| Kesme | `AH` Fonksiyonu | İşlevi | Parametre / Dönüş Kaydedicileri | Kullanıldığı Yer |
|---|---|---|---|---|
| `INT 10h` | `00h` | Video modu ayarlama | `AL`: `00h` (40×25 metin), `03h` (80×25 metin), `13h` (320×200 grafik, 256 renk) | `13.pdf` s.13 |
| `INT 10h` | `02h` | İmleç pozisyonu ayarlama | `DH`=satır, `DL`=sütun, `BH`=sayfa (0..7) | `13.pdf` s.13, 16, 20 |
| `INT 10h` | `03h` | İmleç pozisyonu okuma | Giriş: `BH`=sayfa; Çıkış: `DH`=satır, `DL`=sütun | `13.pdf` s.13, 16, 20 |
| `INT 10h` | `05h` | Aktif sayfa seçme | `AL`=sayfa no | `13.pdf` s.13 |
| `INT 10h` | `06h` / `07h` | Sayfayı yukarı/aşağı kaydırarak temizleme | `AL`=satır (`00h`=tüm alan), `BH`=stil, `CH/CL`=sol üst, `DH/DL`=sağ alt | `13.pdf` s.22 (tablo) |
| `INT 10h` | `08h` | İmleçten karakter/stil okuma | `BH`=sayfa; Çıkış: `AL`=karakter, `AH`=stil | `13.pdf` s.14 (tablo) |
| `INT 10h` | `09h` | İmlece stilli karakter yazma | `AL`=karakter, `BH`=sayfa, `BL`=stil, `CX`=tekrar | `13.pdf` s.14 (tablo) |
| `INT 10h` | `0Ah` | İmlece karakter yazma (stilsiz) | `AL`=karakter, `BH`=sayfa, `CX`=tekrar sayısı | `13.pdf` s.14, 16, 20 |
| `INT 10h` | `0Ch` / `0Dh` | Grafik modda piksel yazma / okuma | `AL`=renk, `CX`=sütun, `DX`=satır (grafik modu gerekir) | `13.pdf` s.14 (tablo) |
| `INT 10h` | `0Eh` | Teletype otomatik karakter yazdırma | `AL`=karakter (imleci ilerletir ve kaydırır) | `13.pdf` s.21 |
| `INT 10h` | `13h` | Dizi (string) yazdırma | `AL`=mod (0/1), `BH`=sayfa, `BL`=stil (örn. `11110000b`), `CX`=uzunluk, `DH/DL`=satır/sütun, `ES:BP`=dizi adresi | `13.pdf` s.21 |
| `INT 16h` | `00h` | Klavyeden beklemeli karakter okuma | Çıkış: `AL`=ASCII, `AH`=scan code (tampondan siler) | `13.pdf` s.17, 18, 20 |
| `INT 16h` | `01h` | Klavye tampon kontrolü (beklemesiz) | `ZF=1` ise boş; `ZF=0` ise `AL`=ASCII, `AH`=scan code (tampondan silmez) | `13.pdf` s.17, 18 |
| `INT 21h` | `01h` | Karakter okuma + ekrana yankılama | Çıkış: `AL`=karakter | `13.pdf` s.24 (tablo) |
| `INT 21h` | `02h` | Ekrana karakter yazdırma | Giriş: `DL`=karakter (`AL=DL` olur, imleç ilerler) | `13.pdf` s.24 (tablo) |
| `INT 21h` | `06h` | Direkt I/O (`DL=0..254` yaz, `DL=255` oku) | Okumada `ZF=1` ise yok, `ZF=0` ise `AL`=karakter | `13.pdf` s.24 (tablo) |
| `INT 21h` | `07h` | Yankısız klavyeden karakter okuma | Çıkış: `AL`=karakter | `13.pdf` s.24 (tablo) |
| `INT 21h` | `09h` | `$` ile biten string yazdırma | `DS:DX` -> `'hello world$'` | `13.pdf` s.25 |
| `INT 21h` | `0Bh` | Girdi durum kontrolü | Çıkış: `AL=00h` (yok) / `0FFh` (var) | `13.pdf` s.26 (tablo) |
| `INT 21h` | `0Ch` | Klavye tamponunu temizle + oku | `AL` (`01h`, `06h`, `07h`, `08h`, `0Ah`) | `13.pdf` s.26 (tablo) |
| `INT 21h` | `0Eh` | Varsayılan sürücüyü ayarlama | `DL` (0=A, 1=B, 2=C); Çıkış: `AL` | `13.pdf` s.29, 33 |
| `INT 21h` | `19h` | Geçerli varsayılan sürücüyü alma | Çıkış: `AL` (0=A, 1=B, 2=C) | `13.pdf` s.29 |
| `INT 21h` | `2Ah` | Sistem tarihini alma | `CX`=yıl, `DH`=ay, `DL`=gün, `AL`=haftanın günü (0=Pazar) | `13.pdf` s.26 |
| `INT 21h` | `2Ch` | Sistem saatini alma | `CH`=saat, `CL`=dakika, `DH`=saniye, `DL`=salise | `13.pdf` s.26 (tablo) |
| `INT 21h` | `39h` / `3Ah` | Klasör oluşturma / silme | `DS:DX` -> ASCIIZ (`'C:\klasor1',0`), `CF` hata bayrağı | `13.pdf` s.30, 31 |
| `INT 21h` | `3Bh` / `47h` | Geçerli dizini ayarlama / alma | `3Bh`: `DS:DX`; `47h`: `DL` (0=varsayılan), `DS:SI` (64 byte buffer) | `13.pdf` s.32, 33 |
| `INT 21h` | `3Ch` / `3Dh` | Dosya oluşturma / açma | `DS:DX` -> ASCIIZ; `3Ch`: `CX`=özellikler; `3Dh`: `AL`=mod (0/1/2); Çıkış: `AX`=file handle | `13.pdf` s.34, 35, 36, 37 |
| `INT 21h` | `3Eh` | Dosya kapatma | `BX`=file handle | `13.pdf` s.35, 36, 37 |
| `INT 21h` | `3Fh` / `40h` | Dosyadan okuma / dosyaya yazma | `BX`=file handle, `CX`=byte sayısı, `DS:DX`=buffer/veri; Çıkış: `AX`=okunan/yazılan byte | `13.pdf` s.37 |
| `INT 21h` | `41h` | Dosya silme | `DS:DX` -> ASCIIZ dosya adı | `13.pdf` s.34, 36 |
| `INT 21h` | `42h` | Dosya işaretçisi konumlandırma (`lseek`) | `AL` (0=baş, 1=mevcut, 2=son), `BX`=handle, `CX:DX`=ofset | `13.pdf` s.37 |
| `INT 21h` | `4Ch` | İşletim sistemine dönüş (`mov ax, 4c00h`) | `AL`=çıkış kodu | `8.pdf` s.25, `12.pdf`, `13.pdf` s.26 |
| `INT 21h` | `56h` | Dosya/klasör taşıma veya yeniden adlandırma | `DS:DX`=eski yol (ASCIIZ), `ES:DI`=yeni yol (ASCIIZ) | `13.pdf` s.39 |

*(Ayrıca `13.pdf` s.8'de BIOS kesmesi örneği olarak `INT 11h`, s.9'daki emu8086 Quick Reference ekranında ise `INT 12h`, `INT 13h`, `INT 15h/86h`, `INT 19h`, `INT 1Ah`, `INT 20h`, `INT 33h` listelenmiş; ancak ders örneklerinde kullanılmamıştır.)*

### 4.2. Makrolar ve `emu8086.inc` Durumu

- **`emu8086.inc` KULLANILMAMAKTADIR:** `1.pdf`–`13.pdf` arasında `include 'emu8086.inc'` veya `PRINTN`/`SCAN_NUM`/`DEFINE_...` gibi hazır kütüphane makrolarına hiç yer verilmemiştir. Tüm ekran ve klavye I/O işlemleri doğrudan `INT 10h`, `INT 16h` ve `INT 21h` ile öğretilmektedir.
- **Kullanıcı Tanımlı Makrolar (`12.pdf`, s.35–39):**
  - Sözdizimi: `Ad MACRO [param1, param2]` ... `ENDM`
  - Makro çağrılmadan önce tanımlanmalıdır ve çağrıldığı her yerde kod içine inline olarak genişletilir.
  - Makro içinde etiket kullanılacaksa `LOCAL etiket1, etiket2` bildirimi zorunludur (`12.pdf`, s.37).

### 4.3. Prosedürler (`PROC`/`ENDP`) ve Yığın / Parametre Aktarımı

- **Prosedür Yapısı (`12.pdf`, s.32–34):**
  - `code segment` içinde (genellikle ana programın `int 21h` çıkışının hemen altında, `ends` bloğunun içinde) `prosedür_adi PROC` ... `RET` ... `prosedür_adi ENDP` biçiminde tanımlanır ve `CALL prosedür_adi` ile çağrılır.
- **Parametre Aktarım Modeli:**
  - Ders slaytlarında `[BP+4]` gibi yığın çerçevesi (stack frame) üzerinden parametre aktarımı **kullanılmamıştır**.
  - Parametreler **registerlar üzerinden** (`SI`, `DI`, `AL`, `CX` vb.) ve çıktılar **paylaşılan `data segment` değişkenleri üzerinden** (`bosluksayisi`, `ayni`) aktarılır.
- **Yığın (`Stack`) Kullanımı:**
  - `10.pdf` (s.4–9, 17–18, 51): `PUSH`, `POP`, `PUSHA`, `POPA`, `PUSHF`, `POPF` ve `SS:SP` çalışma mantığı (LIFO, SP'nin `PUSH` ile `-2`, `POP` ile `+2` değişmesi, `PUSHA` içinde `SP` değerinin değiştirilmeden saklanması).
  - `13.pdf` (s.16, 20): `INT 10h` (`AH=0Ah`) gibi `CX` registerını tekrar sayısı için kullanan kesme çağrılarının öncesinde dış döngü sayacını korumak için `PUSH CX` ... `POP CX` kalıbı aktif olarak kullanılır.

### 4.4. Sanal Aygıtlar ve Sanal Dosya Sistemi

- **Harici Sanal Aygıtlar (`#start=led_display.exe#`, `IN`/`OUT` portları, Stepper Motor, Termometre, Traffic Lights vb.):** `1.pdf`–`13.pdf` içinde **kullanılmamaktadır** (`IN`/`OUT` port örnekleri yoktur).
- **Kullanılan emu8086 Sanal Bileşenleri:**
  1. **Sanal Ekran (`Screen` penceresi):** `INT 10h` ve `INT 21h` (`01h/02h/06h/09h/0Bh`) çıktıları için (`13.pdf` s.26 notu: *"Emulatör içerisindeki screen penceresi açılarak test edilebilir"*).
  2. **Klavye Tamponu:** `INT 16h` (`00h`, `01h`) ve `INT 21h` (`01h`, `06h`, `07h`, `0Bh`, `0Ch`).
  3. **Sanal DOS Dosya Sistemi:** `C:\emu8086\vdrive\x` (sürücü harfi `A`, `B`, `C` vb. belirtildiğinde `C:\emu8086\vdrive\C\mydir`) ve göreli yol kullanıldığında varsayılan `C:\emu8086\MyBuild\` dizini (`13.pdf` s.28–39).

---

## 5. Güven Skoru ve Açık Sorular

- **Güven Skoru:** **%97 (Yüksek)**
  - `1.pdf`–`13.pdf`, `mps_odev1.pdf`, `Take Home Exams Template-Mikroislemciler.zip` ve `3. Hafta Ek-Videolar` zip içeriği eksiksiz incelendi.
  - Yalnızca metin katmanı olmayan/görüntü gömülü slaytlar (`8.pdf` p.27, `11.pdf` tablo slaytları, `12.pdf` p.36, `13.pdf` tüm kesme tablosu görselleri) ayrıca `pdftoppm`/`pdfimages` + `tesseract` OCR ile okunarak doğrulandı.
  - Çift sütunlu slaytlardaki kod blokları mantıksal olarak birbirinden ayrıştırıldı.
- **Açık Sorular / Notlar:**
  1. `Mikroişlemciler` klasörünün üst dizininde ayrıca `Final Soruları/` klasörü mevcuttur (görev kapsamı dışında bırakıldığı için analiz edilmemiştir; final sınavlarında çıkan özgün 8086 Assembly soruları istenirse ayrı incelenebilir).
  2. `13.pdf` s.30–31'de açıklama yorumu `C:\emu8086\vdrive\C\mydir` yolunu gösterirken kodda `'C:\klasor1',0` kullanılmıştır; ayrıca `11.pdf` s.37–38'de soru metni `11001001b` / `sayi2` derken çözüm kodu `sayi db 11001000b` / `sayi3` kullanmaktadır (yukarıda her ikisi de olduğu gibi korunmuştur).
  3. Ders slaytlarında `5 Uygulama Lab` ve `Quizler` olduğu belirtilse de (`1.pdf`), bu `Ders Notları/` alt dizininde ayrıca lab föyü PDF'i bulunmamaktadır; uygulama soruları doğrudan `9.pdf`–`13.pdf` içine gömülü `SORU` slaytları olarak verilmiştir.
