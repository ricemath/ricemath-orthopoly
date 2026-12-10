# Install orthopoly

## Requirements

- The Go version in the `go` line of [go.mod](go.mod).
- No C compiler. The module is pure Go.

## Add the module

```text
go get ricemath.com/orthopoly@latest
```

To use a fixed version, run `go get ricemath.com/orthopoly@v0.1.1`.

Import the package with this line:

```go
import "ricemath.com/orthopoly"
```

## Check

```go
package main

import (
	"fmt"

	"ricemath.com/orthopoly"
)

func main() { fmt.Println(orthopoly.Version) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the `go/` folder of the repository, which Go reads from 1.25.

## Offline builds

Run `go mod vendor` while you have network access.
Then build with `go build -mod=vendor`.

## Work from a clone

```text
git clone https://github.com/ricemath/ricemath-orthopoly
cd ricemath-orthopoly/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The package `ricemath.com/orthopoly/cgo` calls the C library of the repository.
It builds only with the build tag `ricemath_capi`.
Build the C library first. Then run `go test -tags ricemath_capi ./cgo/...`.
