# Maintainer: Joao
pkgname=nautilus-open-terminal
pkgver=0.1.0
pkgrel=1
pkgdesc="Nautilus extension for opening terminals, implemented in Rust"
arch=('x86_64')
url="https://github.com/geonizeli/nautilus-open-terminal"
license=('GPL-3.0-or-later')
depends=('glib2' 'nautilus')
makedepends=('cargo' 'pkgconf')
source=()
sha256sums=()

build() {
  cd "$startdir"
  cargo build --release --locked
}

package() {
  cd "$startdir"
  make DESTDIR="$pkgdir" PREFIX=/usr install
}

