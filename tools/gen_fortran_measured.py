"""Write the measured generics region of fortran/src/ricemath_orthopoly.f90.

Run: python3 -I tools/gen_fortran_measured.py
The region between the BEGIN and END marker lines is replaced; nothing else changes.
"""
import pathlib

FAMILIES = [
    ("legendre_p", 0), ("chebyshev_t", 0), ("chebyshev_u", 0), ("hermite_h", 0),
    ("hermite_he", 0), ("laguerre_l", 0), ("gen_laguerre_l", 1), ("gegenbauer_c", 1),
    ("jacobi_p", 2),
]
BEGIN = "  ! BEGIN GENERATED MEASURED REGION (tools/gen_fortran_measured.py)"
END = "  ! END GENERATED MEASURED REGION"
KINDS = [("", "c_double"), ("_f32", "c_float")]


def spec() -> list:
    """Return the declaration lines."""
    o = []
    for suf, kind in KINDS:
        o += [
            f"  type, public :: rm_measured{suf}",
            f"    real({kind}) :: value = 0, std_dev = 0",
            f"  end type rm_measured{suf}",
            f"  type, public :: rm_measured_result{suf}",
            f"    real({kind}) :: value = 0, std_dev = 0",
            "    integer(c_int32_t) :: note = 0",
            f"    real({kind}) :: grad(3) = 0",
            f"  end type rm_measured_result{suf}",
        ]
    o += [
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_BAD_STD_DEV = 10_c_int32_t",
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_BAD_CORRELATION = 11_c_int32_t",
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_UNAVAILABLE = 12_c_int32_t",
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_NONE = 0_c_int32_t",
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_NEAR_LIMIT = 1_c_int32_t",
        "  integer(c_int32_t), parameter, public :: RM_ORTHOPOLY_NOTE_UNAVAILABLE = 2_c_int32_t",
        "  public :: rm_orthopoly_note_text, rm_orthopoly_note_kind, rm_orthopoly_note_input",
        "  interface",
        "    function c_note_text(note) bind(C, name='rm_orthopoly_note_text')",
        "      import",
        "      integer(c_int32_t), value :: note",
        "      type(c_ptr) :: c_note_text",
        "    end function c_note_text",
    ]
    for fam, _ in FAMILIES:
        for d in ("", "_with_derivative"):
            for suf, _kind in KINDS:
                c = f"rm_orthopoly_{fam}{d}_propagate{suf}"
                o += [
                    f"    function c_{fam}{d}{suf}(n, v, u, r, ov, ou, on, og, detail) &",
                    f"      bind(C, name='{c}')",
                    "      import",
                    "      integer(c_size_t), value :: n",
                    "      type(c_ptr), value :: v, u, r, ov, ou, on, og, detail",
                    f"      integer(c_int32_t) :: c_{fam}{d}{suf}",
                    f"    end function c_{fam}{d}{suf}",
                ]
    o.append("  end interface")
    for fam, _ in FAMILIES:
        for d in ("", "_with_derivative"):
            for suf, _kind in KINDS:
                g = f"rm_orthopoly_{fam}{d}{suf}"
                o += [
                    f"  interface {g}",
                    f"    procedure :: {g}",
                    f"    module procedure {g}_measured",
                    "  end interface",
                ]
    return o


def procs() -> list:
    """Return the procedure lines."""
    o = [
        "  function rm_orthopoly_note_kind(note) result(kind)",
        "    integer(c_int32_t), intent(in) :: note",
        "    integer(c_int32_t) :: kind",
        "    kind = iand(note, 255_c_int32_t)",
        "  end function rm_orthopoly_note_kind",
        "  function rm_orthopoly_note_input(note) result(index)",
        "    integer(c_int32_t), intent(in) :: note",
        "    integer(c_int32_t) :: index",
        "    index = ishft(note, -8)",
        "  end function rm_orthopoly_note_input",
        "  function rm_orthopoly_note_text(note) result(text)",
        "    integer(c_int32_t), intent(in) :: note",
        "    character(len=:), allocatable :: text",
        "    character(kind=c_char), pointer :: s(:)",
        "    type(c_ptr) :: p",
        "    integer :: i, k",
        "    p = c_note_text(note)",
        "    if (.not. c_associated(p)) then",
        "      text = ''",
        "      return",
        "    end if",
        "    call c_f_pointer(p, s, [256])",
        "    k = 0",
        "    do while (k < 256)",
        "      if (s(k + 1) == c_null_char) exit",
        "      k = k + 1",
        "    end do",
        "    allocate (character(len=k) :: text)",
        "    do i = 1, k",
        "      text(i:i) = s(i)",
        "    end do",
        "  end function rm_orthopoly_note_text",
    ]
    for fam, np in FAMILIES:
        nin = np + 1
        names = [f"p{i}" for i in range(1, np + 1)] + ["x"]
        for d in ("", "_with_derivative"):
            nout = 2 if d else 1
            for suf, kind in KINDS:
                f = f"rm_orthopoly_{fam}{d}{suf}_measured"
                ix = "(k)" if d else ""
                o += [
                    f"  function {f}(n, {', '.join(names)}, res, detail, corr) result(status)",
                    "    integer(c_size_t), intent(in) :: n",
                    f"    type(rm_measured{suf}), intent(in) :: {', '.join(names)}",
                    f"    type(rm_measured_result{suf}), intent(inout) :: res"
                    + ("(2)" if d else ""),
                    "    type(rm_orthopoly_error), intent(inout), target, optional :: detail",
                    f"    real({kind}), intent(in), optional :: corr(:,:)",
                    "    integer(c_int32_t) :: status",
                    f"    real({kind}), target :: v({nin}), u({nin}), r({nin * nin})",
                    f"    real({kind}), target :: ov({nout}), ou({nout}), og({nout * nin})",
                    f"    integer(c_int32_t), target :: on({nout})",
                    "    type(c_ptr) :: pr, pd",
                    "    integer :: i, j, k",
                ]
                for i, nm in enumerate(names, 1):
                    o += [f"    v({i}) = {nm}%value", f"    u({i}) = {nm}%std_dev"]
                o += [
                    "    pr = c_null_ptr",
                    "    pd = c_null_ptr",
                    "    if (present(corr)) then",
                    f"      if (size(corr, 1) /= {nin} .or. size(corr, 2) /= {nin}) then",
                    "        status = RM_ORTHOPOLY_BAD_CORRELATION",
                    "        return",
                    "      end if",
                    f"      do i = 1, {nin}",
                    f"        do j = 1, {nin}",
                    f"          r((i - 1) * {nin} + j) = corr(i, j)",
                    "        end do",
                    "      end do",
                    "      pr = c_loc(r)",
                    "    end if",
                    "    if (present(detail)) pd = c_loc(detail)",
                    f"    status = c_{fam}{d}{suf}(n, c_loc(v), c_loc(u), pr, c_loc(ov), "
                    + "c_loc(ou), c_loc(on), c_loc(og), pd)",
                    "    if (status /= 0_c_int32_t) return",
                    f"    do k = 1, {nout}",
                    f"      res{ix}%value = ov(k)",
                    f"      res{ix}%std_dev = ou(k)",
                    f"      res{ix}%note = on(k)",
                    f"      res{ix}%grad = 0",
                    f"      res{ix}%grad(1:{nin}) = og((k - 1) * {nin} + 1:k * {nin})",
                    "    end do",
                    f"  end function {f}",
                ]
    return o


def main() -> None:
    """Rewrite the generated block of the Fortran module."""
    path = pathlib.Path(__file__).resolve().parent.parent / "fortran/src/ricemath_orthopoly.f90"
    lines = path.read_text().split("\n")
    if BEGIN in lines:
        a, b = lines.index(BEGIN), lines.index(END)
        head, tail = lines[:a], lines[b + 1:]
    else:
        k = lines.index("end module ricemath_orthopoly")
        head, tail = lines[:k], lines[k:]
    out = [*head, BEGIN, *spec(), "contains", *procs(), END, *tail]
    path.write_text("\n".join(out))


main()
