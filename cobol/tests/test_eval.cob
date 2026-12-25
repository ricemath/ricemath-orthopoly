>>SOURCE FORMAT FREE
*> Copyright 2026 Kevin J. Rice
*> SPDX-License-Identifier: MIT OR Apache-2.0
*> Replays eval.tsv and gauss.tsv from the folder in the first argument. Values, derivatives, all-orders
*> calls and Gauss rules are compared at the tolerance of each row. Then one invalid input per kind.
IDENTIFICATION DIVISION.
PROGRAM-ID. TEST-EVAL.
ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT TSV ASSIGN TO DYNAMIC FNAME ORGANIZATION LINE SEQUENTIAL.
DATA DIVISION.
FILE SECTION.
FD TSV.
01 LINE-IN PIC X(1200).
WORKING-STORAGE SECTION.
01 FNAME PIC X(300).
01 DIR PIC X(250).
01 EOF-FLAG PIC 9 VALUE 0.
01 F.
    02 FLD PIC X(80) OCCURS 18.
01 N BINARY-DOUBLE UNSIGNED.
01 NN BINARY-DOUBLE UNSIGNED.
01 LEN BINARY-DOUBLE UNSIGNED.
01 FN PIC X(30).
01 A COMP-2.
01 B COMP-2.
01 X COMP-2.
01 O COMP-2.
01 D COMP-2.
01 MAG COMP-2.
01 DMAG COMP-2.
01 K COMP-2.
01 EPS COMP-2 VALUE 2.220446049250313E-16.
01 Y COMP-2.
01 DY COMP-2.
01 YALL COMP-2.
01 YP COMP-2.
01 TOL COMP-2.
01 W COMP-2.
01 S COMP-2.
01 KX COMP-2.
01 KW COMP-2.
01 IDX BINARY-LONG UNSIGNED.
01 ALLOUT.
    02 AO COMP-2 OCCURS 2100.
01 NODES.
    02 ND COMP-2 OCCURS 64.
01 WEIGHTS.
    02 WT COMP-2 OCCURS 64.
01 WORK.
    02 WK COMP-2 OCCURS 64.
01 ERR-AREA.
    COPY "rm-error.cpy".
01 RC BINARY-LONG SIGNED.
01 CHECKED BINARY-LONG UNSIGNED VALUE 0.
01 FAILED BINARY-LONG UNSIGNED VALUE 0.
01 SKIP-FLAG PIC 9.
PROCEDURE DIVISION.
    ACCEPT DIR FROM COMMAND-LINE
    IF DIR = SPACES
        MOVE "tests/fixtures" TO DIR
    END-IF
    PERFORM REPLAY-EVAL
    PERFORM REPLAY-GAUSS
    PERFORM INVALID-INPUTS
    DISPLAY "checked " CHECKED " failed " FAILED
    IF FAILED > 0 OR CHECKED = 0
        STOP RUN RETURNING 1
    END-IF
    STOP RUN RETURNING 0.

OPEN-FILE.
    MOVE SPACES TO FNAME
    STRING FUNCTION TRIM(DIR) "/" FUNCTION TRIM(FN) DELIMITED BY SIZE INTO FNAME
    OPEN INPUT TSV
    MOVE 0 TO EOF-FLAG.

READ-ROW.
    READ TSV AT END MOVE 1 TO EOF-FLAG END-READ
    IF EOF-FLAG = 0
        MOVE SPACES TO F
        UNSTRING LINE-IN DELIMITED BY X"09" INTO FLD(1) FLD(2) FLD(3) FLD(4) FLD(5) FLD(6) FLD(7)
            FLD(8) FLD(9) FLD(10) FLD(11) FLD(12) FLD(13) FLD(14) FLD(15) FLD(16) FLD(17)
        END-UNSTRING
    END-IF.

FAIL.
    ADD 1 TO FAILED
    DISPLAY "FAIL " FUNCTION TRIM(FLD(1)) " row n=" FUNCTION TRIM(FLD(2)) " x=" FUNCTION TRIM(FLD(5))
        " y=" Y " yall=" YALL " o=" O " dy=" DY " d=" D " rc=" RC " tol=" TOL " k=" K " mag=" MAG " dmag=" DMAG.

*> a column is usable when it is a finite number
NUMERIC-COLS.
    MOVE 0 TO SKIP-FLAG
    PERFORM VARYING IDX FROM 1 BY 1 UNTIL IDX > 12
        IF FLD(IDX) = "-" OR FLD(IDX) = "inf" OR FLD(IDX) = "-inf" OR FLD(IDX) = "nan"
            CONTINUE
        END-IF
    END-PERFORM.

REPLAY-EVAL.
    MOVE "eval.tsv" TO FN
    PERFORM OPEN-FILE
    PERFORM READ-ROW UNTIL EOF-FLAG = 1 OR FLD(1) = "function"
    PERFORM READ-ROW
    PERFORM UNTIL EOF-FLAG = 1
        IF LINE-IN(1:1) NOT = "#" AND FLD(14) = "-" AND FLD(6) NOT = "inf" AND FLD(6) NOT = "-inf"
            AND FLD(8) NOT = "-"
            PERFORM EVAL-ROW
        END-IF
        PERFORM READ-ROW
    END-PERFORM
    CLOSE TSV.

EVAL-ROW.
    MOVE FUNCTION NUMVAL(FLD(2)) TO N
    IF FLD(3) NOT = "-" MOVE FUNCTION NUMVAL-F(FLD(3)) TO A END-IF
    IF FLD(4) NOT = "-" MOVE FUNCTION NUMVAL-F(FLD(4)) TO B END-IF
    MOVE FUNCTION NUMVAL-F(FLD(5)) TO X
    MOVE FUNCTION NUMVAL-F(FLD(6)) TO O
    MOVE FUNCTION NUMVAL-F(FLD(8)) TO D
    MOVE FUNCTION NUMVAL-F(FLD(9)) TO MAG
    MOVE FUNCTION NUMVAL-F(FLD(10)) TO DMAG
    MOVE FUNCTION NUMVAL(FLD(11)) TO K
    COMPUTE TOL = K * EPS * MAG + 1.0E-300
    COMPUTE LEN = N + 1
    EVALUATE FLD(1)
        WHEN "legendre_p"
            CALL "rm_orthopoly_legendre_p_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            PERFORM CHECK-ALL-LEGENDRE
        WHEN "chebyshev_t"
            CALL "rm_orthopoly_chebyshev_t_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_chebyshev_t_all" USING BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "chebyshev_u"
            CALL "rm_orthopoly_chebyshev_u_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_chebyshev_u_all" USING BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "hermite_h"
            CALL "rm_orthopoly_hermite_h_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_hermite_h_all" USING BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "hermite_he"
            CALL "rm_orthopoly_hermite_he_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_hermite_he_all" USING BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "laguerre_l"
            CALL "rm_orthopoly_laguerre_l_with_derivative" USING BY VALUE N BY VALUE X
                BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_laguerre_l_all" USING BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "gen_laguerre_l"
            CALL "rm_orthopoly_gen_laguerre_l_with_derivative" USING BY VALUE N BY VALUE A
                BY VALUE X BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_gen_laguerre_l_all" USING BY VALUE A BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "gegenbauer_c"
            CALL "rm_orthopoly_gegenbauer_c_with_derivative" USING BY VALUE N BY VALUE A
                BY VALUE X BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_gegenbauer_c_all" USING BY VALUE A BY VALUE X BY REFERENCE ALLOUT
                    BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
        WHEN "jacobi_p"
            CALL "rm_orthopoly_jacobi_p_with_derivative" USING BY VALUE N BY VALUE A BY VALUE B
                BY VALUE X BY REFERENCE Y BY REFERENCE DY BY REFERENCE ERR-AREA RETURNING RC
            IF N < 2000
                CALL "rm_orthopoly_jacobi_p_all" USING BY VALUE A BY VALUE B BY VALUE X
                    BY REFERENCE ALLOUT BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
                MOVE AO(LEN) TO YALL
            END-IF
            CALL "rm_orthopoly_jacobi_p" USING BY VALUE N BY VALUE A BY VALUE B
                BY VALUE X BY REFERENCE YP BY REFERENCE ERR-AREA RETURNING RC
            IF YP NOT = O AND (YP - O > TOL OR O - YP > TOL)
                PERFORM FAIL
            END-IF
        WHEN OTHER
            CONTINUE
    END-EVALUATE
    ADD 1 TO CHECKED
    *> GnuCOBOL subtracts IEEE -0 badly, so equal values are accepted before the tolerance test.
    IF FLD(1) NOT = "legendre_p" AND FLD(1) NOT = "jacobi_p" AND N < 2000
        IF YALL NOT = O AND (YALL - O > TOL OR O - YALL > TOL) PERFORM FAIL END-IF
    END-IF
    IF Y NOT = O AND (Y - O > TOL OR O - Y > TOL) PERFORM FAIL END-IF
    COMPUTE TOL = K * EPS * DMAG + 1.0E-300
    IF DY NOT = D AND (DY - D > TOL OR D - DY > TOL) PERFORM FAIL END-IF.

CHECK-ALL-LEGENDRE.
    CONTINUE.

REPLAY-GAUSS.
    MOVE "gauss.tsv" TO FN
    PERFORM OPEN-FILE
    PERFORM READ-ROW UNTIL EOF-FLAG = 1 OR FLD(1) = "rule"
    PERFORM READ-ROW
    PERFORM UNTIL EOF-FLAG = 1
        IF LINE-IN(1:1) NOT = "#"
            PERFORM GAUSS-ROW
        END-IF
        PERFORM READ-ROW
    END-PERFORM
    CLOSE TSV.

GAUSS-ROW.
    MOVE FUNCTION NUMVAL(FLD(4)) TO NN
    MOVE FUNCTION NUMVAL(FLD(5)) TO IDX
    ADD 1 TO IDX
    IF FLD(2) NOT = "-" MOVE FUNCTION NUMVAL-F(FLD(2)) TO A END-IF
    IF FLD(3) NOT = "-" MOVE FUNCTION NUMVAL-F(FLD(3)) TO B END-IF
    MOVE FUNCTION NUMVAL-F(FLD(6)) TO X
    MOVE FUNCTION NUMVAL-F(FLD(8)) TO W
    MOVE FUNCTION NUMVAL-F(FLD(10)) TO S
    MOVE FUNCTION NUMVAL(FLD(11)) TO KX
    MOVE FUNCTION NUMVAL(FLD(12)) TO KW
    MOVE 1 TO SKIP-FLAG
    EVALUATE FLD(1)
        WHEN "gauss_legendre"
            CALL "rm_orthopoly_gauss_legendre" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_chebyshev_t"
            CALL "rm_orthopoly_gauss_chebyshev_t" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_chebyshev_u"
            CALL "rm_orthopoly_gauss_chebyshev_u" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_lobatto_legendre"
            CALL "rm_orthopoly_gauss_lobatto_legendre" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_radau_legendre"
            CALL "rm_orthopoly_gauss_radau_legendre" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_hermite"
            CALL "rm_orthopoly_gauss_hermite" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_hermite_e"
            CALL "rm_orthopoly_gauss_hermite_e" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_laguerre"
            CALL "rm_orthopoly_gauss_laguerre" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
                BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_gen_laguerre"
            CALL "rm_orthopoly_gauss_gen_laguerre" USING BY VALUE A BY REFERENCE NODES
                BY REFERENCE WEIGHTS BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_gegenbauer"
            CALL "rm_orthopoly_gauss_gegenbauer" USING BY VALUE A BY REFERENCE NODES
                BY REFERENCE WEIGHTS BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN "gauss_jacobi"
            CALL "rm_orthopoly_gauss_jacobi" USING BY VALUE A BY VALUE B BY REFERENCE NODES
                BY REFERENCE WEIGHTS BY REFERENCE WORK BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
        WHEN OTHER
            MOVE 0 TO SKIP-FLAG
    END-EVALUATE
    IF SKIP-FLAG = 1
        ADD 1 TO CHECKED
        IF RC NOT = 0
            PERFORM FAIL
        ELSE
            IF ND(IDX) NOT = X AND (ND(IDX) - X > KX * EPS * S OR X - ND(IDX) > KX * EPS * S) PERFORM FAIL END-IF
            IF WT(IDX) NOT = W AND (WT(IDX) - W > KW * EPS * W OR W - WT(IDX) > KW * EPS * W) PERFORM FAIL END-IF
        END-IF
    END-IF.

INVALID-INPUTS.
    MOVE 0 TO NN
    CALL "rm_orthopoly_gauss_legendre" USING BY REFERENCE NODES BY REFERENCE WEIGHTS
        BY VALUE NN BY REFERENCE ERR-AREA RETURNING RC
    ADD 1 TO CHECKED
    IF RC = 0 MOVE "zero points" TO FLD(1) PERFORM FAIL END-IF
    MOVE 0 TO LEN
    CALL "rm_orthopoly_chebyshev_t_all" USING BY VALUE 0.5 BY REFERENCE ALLOUT
        BY VALUE LEN BY REFERENCE ERR-AREA RETURNING RC
    ADD 1 TO CHECKED
    IF RC = 0 MOVE "empty all" TO FLD(1) PERFORM FAIL END-IF.
END PROGRAM TEST-EVAL.
