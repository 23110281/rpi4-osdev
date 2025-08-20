CFILES = $(wildcard *.c)
OFILES = $(CFILES:.c=.o)

GCCFLAGS = -Wall -O2 -ffreestanding -nostdinc -nostdlib -nostartfiles -mstrict-align -mcpu=cortex-a53
GCCPATH = ~/project/source/arm-gcc/arm-gnu-toolchain-14.3.rel1-x86_64-aarch64-none-elf/bin

RUSTC = rustc
RUST_TARGET = aarch64-unknown-none

all: clean kernel8.img

boot.o: boot.S
	$(GCCPATH)/aarch64-none-elf-gcc $(GCCFLAGS) -c boot.S -o boot.o

kernel.o: kernel.rs
	$(RUSTC) --target=$(RUST_TARGET) --crate-type staticlib -C opt-level=2 -C panic=abort --emit=obj -o kernel.o kernel.rs

kernel8.img: boot.o kernel.o
	$(GCCPATH)/aarch64-none-elf-ld -nostdlib boot.o kernel.o -T link.ld -o kernel8.elf
	$(GCCPATH)/aarch64-none-elf-objcopy -O binary kernel8.elf kernel8.img

clean:
	/bin/rm kernel8.elf *.o *.img > /dev/null 2> /dev/null || true
