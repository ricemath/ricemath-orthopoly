package orthopoly

import (
	"errors"
	"fmt"
	"math"
)

// Sentinel errors identify the five input and computation failure categories.
var (
	ErrInvalidInput   = errors.New("invalid input")
	ErrOrderTooLarge  = errors.New("order too large")
	ErrLengthMismatch = errors.New("length mismatch")
	ErrEmptySlice     = errors.New("empty slice")
	ErrNoConvergence  = errors.New("no convergence")
)

// InvalidInputError describes an argument outside its domain.
type (
	InvalidInputError struct{ Name, Reason string }
	// OrderTooLargeError describes an order above the supported limit.
	OrderTooLargeError struct {
		Name       string
		Value, Max int
	}
	// LengthMismatchError describes a slice with the wrong length.
	LengthMismatchError struct {
		Name            string
		Expected, Found int
	}
	// EmptySliceError describes an empty input or output slice.
	EmptySliceError struct{ Name string }
	// NoConvergenceError describes an iteration that exceeded its limit.
	NoConvergenceError struct{ Reason string }
)

func (e *InvalidInputError) Error() string {
	return fmt.Sprintf("invalid input %s: %s", e.Name, e.Reason)
}

func (e *OrderTooLargeError) Error() string {
	return fmt.Sprintf("%s = %d is above the limit %d", e.Name, e.Value, e.Max)
}

func (e *LengthMismatchError) Error() string {
	return fmt.Sprintf("slice %s has length %d, it must have length %d", e.Name, e.Found, e.Expected)
}
func (e *EmptySliceError) Error() string    { return fmt.Sprintf("slice %s is empty", e.Name) }
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// Is reports whether target is ErrOrderTooLarge.
func (e *OrderTooLargeError) Is(target error) bool { return target == ErrOrderTooLarge }

// Is reports whether target is ErrLengthMismatch.
func (e *LengthMismatchError) Is(target error) bool { return target == ErrLengthMismatch }

// Is reports whether target is ErrEmptySlice.
func (e *EmptySliceError) Is(target error) bool { return target == ErrEmptySlice }

// Is reports whether target is ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }

func checkNonNegative(name string, n int) error {
	if n < 0 {
		return &InvalidInputError{name, "must be non-negative"}
	}
	return nil
}

func checkOrder(name string, n int) error {
	if err := checkNonNegative(name, n); err != nil {
		return err
	}
	if n > MaxOrder {
		return &OrderTooLargeError{name, n, MaxOrder}
	}
	return nil
}

func checkFinite[T Float](name string, v T) error {
	if math.IsNaN(float64(v)) || math.IsInf(float64(v), 0) {
		return &InvalidInputError{name, "must be finite"}
	}
	return nil
}

func checkAbove[T Float](name string, v, bound T, reason string) error {
	if checkFinite(name, v) != nil || v <= bound {
		return &InvalidInputError{name, reason}
	}
	return nil
}

func checkSlice(name string, length, extra int) error {
	if length == 0 {
		return &EmptySliceError{name}
	}
	return checkOrder(name, length-min(extra, length))
}

func checkLen(name string, found, expected int) error {
	if found != expected {
		return &LengthMismatchError{name, expected, found}
	}
	return nil
}
