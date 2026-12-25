>>SOURCE FORMAT FREE
*> Copyright 2026 Kevin J. Rice
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Checks rm_orthopoly_max_order and rm_orthopoly_version, and the chebyshev_u_propagate call at a zero-order edge.
IDENTIFICATION DIVISION.
PROGRAM-ID. TEST-INFO.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 MAX-N BINARY-DOUBLE UNSIGNED.
01 VERSION-PTR USAGE POINTER.
01 VERSION-TXT PIC X(16) BASED.
01 N BINARY-DOUBLE UNSIGNED VALUE 0.
01 VALS COMP-2 VALUE 0.5.
01 DEVS COMP-2 VALUE 0.0.
01 OUT-VALUE COMP-2.
01 OUT-SD COMP-2.
01 OUT-NOTE BINARY-LONG UNSIGNED.
01 GRADS COMP-2.
01 ERR-AREA.
    COPY "rm-error.cpy".
01 RC BINARY-LONG SIGNED.
PROCEDURE DIVISION.
    CALL "rm_orthopoly_max_order" RETURNING MAX-N END-CALL
    IF MAX-N NOT = 1048576
        DISPLAY "max_order mismatch"
        STOP RUN RETURNING 1
    END-IF
    CALL "rm_orthopoly_version" RETURNING VERSION-PTR END-CALL
    IF VERSION-PTR = NULL
        DISPLAY "version null"
        STOP RUN RETURNING 1
    END-IF
    SET ADDRESS OF VERSION-TXT TO VERSION-PTR
    IF VERSION-TXT(1:1) < "0" OR VERSION-TXT(1:1) > "9"
        DISPLAY "version text mismatch"
        STOP RUN RETURNING 1
    END-IF
    CALL "rm_orthopoly_chebyshev_u_propagate"
        USING BY VALUE N
              BY REFERENCE VALS
              BY REFERENCE DEVS
              BY VALUE 0
              BY REFERENCE OUT-VALUE
              BY REFERENCE OUT-SD
              BY REFERENCE OUT-NOTE
              BY REFERENCE GRADS
              BY REFERENCE ERR-AREA
        RETURNING RC
    END-CALL
    IF RC NOT = 0 OR OUT-VALUE NOT = 1.0 OR OUT-SD NOT = 0.0 OR GRADS NOT = 0.0
        DISPLAY "chebyshev_u_propagate order 0 mismatch " RC
        STOP RUN RETURNING 1
    END-IF
    DISPLAY "info ok"
    STOP RUN RETURNING 0.
END PROGRAM TEST-INFO.
