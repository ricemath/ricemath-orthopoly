# ricemath-orthopoly for COBOL

COBOL calls the C library (`capi/`) with `CALL ... USING BY VALUE` for numbers and `BY REFERENCE` for results.
Build with GnuCOBOL and link the static C library: `cobc -x -free -static -I cobol/copy example.cob libricemath_orthopoly_capi.a -lm -lpthread -ldl`.

## Plain call

`cobol/examples/example.cob` computes Legendre P_3(0.5) = -0.4375:

```cobol
CALL "rm_orthopoly_legendre_p"
    USING BY VALUE N BY VALUE X
          BY REFERENCE OUT-VALUE BY REFERENCE ERR-AREA
    RETURNING RC
```

The copybooks `cobol/copy/rm-status.cpy` (status and family codes) and `cobol/copy/rm-error.cpy` (error group) are used by every call.

## Measured inputs (uncertainty)

Each `_propagate` function takes the order BY VALUE, then arrays BY REFERENCE: the input values, the standard deviations, an optional
correlation matrix (row-major, `BY VALUE 0` means identity), and the outputs: value, standard deviation, note word and an optional gradient.
`cobol/copy/rm-uncertain.cpy` lists every entry name and the extra status and note codes.

Side by side (generalized Laguerre, order 3):

```cobol
*> plain
CALL "rm_orthopoly_gen_laguerre_l" USING BY VALUE N BY VALUE ALPHA BY VALUE X
    BY REFERENCE PLAIN-OUT BY REFERENCE ERR-AREA RETURNING RC
*> measured
CALL "rm_orthopoly_gen_laguerre_l_propagate" USING BY VALUE N BY REFERENCE VALS BY REFERENCE DEVS
    BY VALUE 0 BY REFERENCE OUT-VALUE BY REFERENCE OUT-SD BY REFERENCE OUT-NOTE BY REFERENCE GRADS
    BY REFERENCE ERR-AREA RETURNING RC
```

Notes: the note word is read even when the status is 0. The low 8 bits are the kind (0 none, 1 near_limit, 2 unavailable);
`DIVIDE OUT-NOTE BY 256` gives the 1-based input index in the quotient and the kind in the remainder.
`CALL "rm_orthopoly_note_text" USING BY VALUE OUT-NOTE RETURNING NOTE-PTR` gives the text.
A negative, infinite or NaN standard deviation returns status 10 with the name `std_dev`.
See `cobol/examples/uncertain.cob`.

Plain calls do not change: their signatures, errors and result bits stay as before.
