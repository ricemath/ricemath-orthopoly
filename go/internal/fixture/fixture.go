// Package fixture reads the shared Rust and Go oracle tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds column names and unparsed tab-separated rows.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read reads a fixture, rejecting inconsistent row widths or a missing header.
func Read(path string) (*Table, error) {
	// The caller supplies repository fixture paths.
	file, err := os.Open(path) //nolint:gosec // Fixture paths are supplied by tests, not external input.
	if err != nil {
		return nil, err
	}
	defer func() { _ = file.Close() }()
	table := &Table{}
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture %s: got %d fields, want %d", path, len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, err
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture %s: missing columns", path)
	}
	return table, nil
}

// Col returns the index of name, or -1 when it is absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a scalar; a dash represents a missing reference value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	return v, err == nil, err
}

// Floats parses a comma-separated list of required scalar values.
func Floats(field string) ([]float64, error) {
	fields := strings.Split(field, ",")
	values := make([]float64, len(fields))
	for i, field := range fields {
		v, ok, err := Float(field)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("fixture list: missing value at %d", i)
		}
		values[i] = v
	}
	return values, nil
}
