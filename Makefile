PREFIX ?= /usr
LIBDIR ?= $(PREFIX)/lib
DATADIR ?= $(PREFIX)/share
NAUTILUS_EXTENSION_DIR ?= $(LIBDIR)/nautilus/extensions-4
GLIB_SCHEMA_DIR ?= $(DATADIR)/glib-2.0/schemas
DESTDIR ?=

LIB_NAME = libnautilus_open_terminal.so
SCHEMA = schemas/com.github.geonizeli.nautilus-open-terminal.gschema.xml

.PHONY: all release install uninstall schema clean package

all: release

release:
	cargo build --release

install: release
	install -Dm755 target/release/$(LIB_NAME) "$(DESTDIR)$(NAUTILUS_EXTENSION_DIR)/$(LIB_NAME)"
	install -Dm644 $(SCHEMA) "$(DESTDIR)$(GLIB_SCHEMA_DIR)/$(notdir $(SCHEMA))"

schema:
	glib-compile-schemas "$(DESTDIR)$(GLIB_SCHEMA_DIR)"

uninstall:
	rm -f "$(DESTDIR)$(NAUTILUS_EXTENSION_DIR)/$(LIB_NAME)"
	rm -f "$(DESTDIR)$(GLIB_SCHEMA_DIR)/$(notdir $(SCHEMA))"

clean:
	cargo clean

package:
	makepkg -Ccf

