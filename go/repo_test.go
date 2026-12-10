package orthopoly

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoRoot returns the parent folder of the folder that holds go.mod.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatalf("go.mod not found above the test folder")
		}
		dir = parent
	}
}

// missing fails the test when RICEMATH_REPO_TESTS is 1, else it skips the test.
func missing(t *testing.T, rel string) {
	t.Helper()
	if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: required repository path is missing", rel)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

// repoFile reads the file rel, a path from the repository root (the parent of go/).
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		if os.IsNotExist(err) {
			missing(t, rel)
		}
		t.Fatal(err)
	}
	return data
}

// repoDir returns the folder rel, a path from the repository root (the parent of go/).
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	path := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	if st, err := os.Stat(path); err != nil || !st.IsDir() {
		missing(t, rel)
	}
	return os.DirFS(path)
}
