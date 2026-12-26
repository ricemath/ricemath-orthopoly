>>SOURCE FORMAT FREE
*> Copyright 2026 Kevin J. Rice
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Checks zernike_radial against its closed form for n = 4, m = 0, and one invalid input (n - |m| odd).
IDENTIFICATION DIVISION.
PROGRAM-ID. TEST-SPECIAL.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 N BINARY-DOUBLE UNSIGNED VALUE 4.
01 M BINARY-DOUBLE SIGNED VALUE 0.
01 RHO COMP-2 VALUE 0.5.
01 OUT-VALUE COMP-2.
01 WANT COMP-2.
01 DIFF COMP-2.
01 ERR-AREA.
    COPY "rm-error.cpy".
01 RC BINARY-LONG SIGNED.
PROCEDURE DIVISION.
    CALL "rm_orthopoly_zernike_radial"
        USING BY VALUE N
              BY VALUE M
              BY VALUE RHO
              BY REFERENCE OUT-VALUE
              BY REFERENCE ERR-AREA
        RETURNING RC
    END-CALL
    COMPUTE WANT = 6 * RHO ** 4 - 6 * RHO ** 2 + 1
    COMPUTE DIFF = FUNCTION ABS(OUT-VALUE - WANT)
    IF RC NOT = 0 OR DIFF > 1.0E-12
        DISPLAY "zernike_radial mismatch " RC
        STOP RUN RETURNING 1
    END-IF
    MOVE 3 TO N
    CALL "rm_orthopoly_zernike_radial"
        USING BY VALUE N
              BY VALUE M
              BY VALUE RHO
              BY REFERENCE OUT-VALUE
              BY REFERENCE ERR-AREA
        RETURNING RC
    END-CALL
    IF RC NOT = 1
        DISPLAY "invalid input not reported " RC
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "special ok"
    STOP RUN RETURNING 0.
END PROGRAM TEST-SPECIAL.
