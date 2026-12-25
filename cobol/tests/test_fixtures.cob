      *> Given the fixture rows of the repository (tests/fixtures/values.tsv),
      *> when COBOL calls the C library in both precisions, then each result
      *> is within the bound of the row. Run from the repository root.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEST-FIXTURES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURES ASSIGN TO "tests/fixtures/values.tsv"
              ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURES.
       01 FIX-LINE PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY RMCZTST.
       COPY RMCZTDET REPLACING ==:TAG:== BY ==DET==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==X64== ==:N:== BY ==512==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==OUT64== ==:N:== BY ==512==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SCR64== ==:N:== BY ==4096==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==A64== ==:N:== BY ==1==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==W64== ==:N:== BY ==1==.
       01 RX64.
          05 RX64-V COMP-2 OCCURS 512 TIMES.
       01 BAND64.
          05 BAND64-V COMP-2 OCCURS 512 TIMES.
       01 START64 COMP-2.
       01 STEP64 COMP-2.
       01 LOW64 COMP-2.
       01 HIGH64 COMP-2.
       01 RATE64 COMP-2.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==X32== ==:N:== BY ==512==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==OUT32== ==:N:== BY ==512==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==SCR32== ==:N:== BY ==4096==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==A32== ==:N:== BY ==1==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==W32== ==:N:== BY ==1==.
       01 RX32.
          05 RX32-V COMP-1 OCCURS 512 TIMES.
       01 BAND32.
          05 BAND32-V COMP-1 OCCURS 512 TIMES.
       01 START32 COMP-1.
       01 STEP32 COMP-1.
       01 LOW32 COMP-1.
       01 HIGH32 COMP-1.
       01 RATE32 COMP-1.

       01 F1 PIC X(32).
       01 F2 PIC X(4096).
       01 F3 PIC X(64).
       01 F4 PIC X(4096).
       01 F5 PIC X(64).
       01 AG1 PIC X(2048).
       01 AG2 PIC X(2048).
       01 AG3 PIC X(2048).
       01 AG4 PIC X(2048).
       01 AG5 PIC X(2048).
       01 AG6 PIC X(2048).
       01 FNAME PIC X(32).
       01 SRC PIC X(4096).
       01 TOK PIC X(64).
       01 NUMS COMP-2 OCCURS 1024 TIMES.
       01 WANT COMP-2 OCCURS 1024 TIMES.
       01 NN BINARY-LONG.
       01 PTR BINARY-LONG.
       01 SLEN BINARY-LONG.
       01 NX BINARY-LONG.
       01 NXU UNSIGNED-LONG.
       01 M UNSIGNED-LONG.
       01 NSCR UNSIGNED-LONG VALUE 4096.
       01 INCL BINARY-LONG.
       01 ST BINARY-LONG.
       01 I BINARY-LONG.
       01 ROWS BINARY-LONG VALUE 0.
       01 FAILS BINARY-LONG VALUE 0.
       01 EOF-FLAG PIC X VALUE "N".
       01 SCALE COMP-2.
       01 MAXSC COMP-2.
       01 EPS COMP-2.
       01 BOUND COMP-2.
       01 GOT COMP-2.
       01 CB COMP-2.
       01 DIFF COMP-2.
       01 STARTD COMP-2.
       01 STEPD COMP-2.
       01 LOWD COMP-2.
       01 HIGHD COMP-2.
       01 RATED COMP-2.
       01 ARD COMP-2.
       01 AID COMP-2.
       01 WRD COMP-2.
       01 WID COMP-2.
       PROCEDURE DIVISION.
       MAIN.
           OPEN INPUT FIXTURES
           PERFORM UNTIL EOF-FLAG = "Y"
              READ FIXTURES
                 AT END MOVE "Y" TO EOF-FLAG
                 NOT AT END PERFORM ONE-LINE
              END-READ
           END-PERFORM
           CLOSE FIXTURES
           IF ROWS < 90
              DISPLAY "FAIL fixture coverage " ROWS
              ADD 1 TO FAILS
           END-IF
           IF FAILS = 0
              DISPLAY "COBOL fixtures: " ROWS " rows PASS in both precisions"
           ELSE
              DISPLAY "COBOL fixtures: " FAILS " checks FAILED"
              MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.
       ONE-LINE.
           IF FIX-LINE(1:1) = "#" OR FIX-LINE(1:8) = "function"
              OR FIX-LINE = SPACES
              EXIT PARAGRAPH
           END-IF
           MOVE SPACES TO F1 F2 F3 F4 F5
           UNSTRING FIX-LINE DELIMITED BY X"09"
              INTO F1 F2 F3 F4 F5
           MOVE F1 TO FNAME
           IF F3 NOT = SPACES
              DISPLAY "FAIL unexpected error fixture " FNAME
              ADD 1 TO FAILS
              EXIT PARAGRAPH
           END-IF
           MOVE 1 TO SCALE
           IF F5 NOT = SPACES COMPUTE SCALE = FUNCTION NUMVAL-F(F5) END-IF
           MOVE SPACES TO AG1 AG2 AG3 AG4 AG5 AG6
           UNSTRING F2 DELIMITED BY ";"
              INTO AG1 AG2 AG3 AG4 AG5 AG6
           MOVE F4 TO SRC
           PERFORM PARSE-LIST
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NN
              MOVE NUMS(I) TO WANT(I)
           END-PERFORM
           EVALUATE FNAME
              WHEN "band_frequencies"
                 COMPUTE LOWD = FUNCTION NUMVAL-F(AG1)
                 COMPUTE HIGHD = FUNCTION NUMVAL-F(AG2)
                 COMPUTE M = FUNCTION NUMVAL-F(AG3)
                 COMPUTE INCL = FUNCTION NUMVAL-F(AG4)
              WHEN "czt"
                 COMPUTE STARTD = FUNCTION NUMVAL-F(AG1)
                 COMPUTE STEPD = FUNCTION NUMVAL-F(AG2)
                 COMPUTE M = FUNCTION NUMVAL-F(AG3)
                 MOVE AG4 TO SRC
              WHEN "czt_spiral"
                 COMPUTE ARD = FUNCTION NUMVAL-F(AG1)
                 COMPUTE AID = FUNCTION NUMVAL-F(AG2)
                 COMPUTE WRD = FUNCTION NUMVAL-F(AG3)
                 COMPUTE WID = FUNCTION NUMVAL-F(AG4)
                 COMPUTE M = FUNCTION NUMVAL-F(AG5)
                 MOVE AG6 TO SRC
              WHEN "zoom_fft"
                 COMPUTE LOWD = FUNCTION NUMVAL-F(AG1)
                 COMPUTE HIGHD = FUNCTION NUMVAL-F(AG2)
                 COMPUTE RATED = FUNCTION NUMVAL-F(AG3)
                 COMPUTE M = FUNCTION NUMVAL-F(AG4)
                 COMPUTE INCL = FUNCTION NUMVAL-F(AG5)
                 MOVE AG6 TO SRC
           END-EVALUATE
           IF FNAME NOT = "band_frequencies"
              PERFORM PARSE-LIST
              COMPUTE NX = NN / 2
              MOVE NX TO NXU
           END-IF
           PERFORM ROW-64
           PERFORM ROW-32
           ADD 1 TO ROWS.
       PARSE-LIST.
           MOVE 1 TO PTR
           MOVE 0 TO NN
           COMPUTE SLEN = FUNCTION LENGTH(FUNCTION TRIM(SRC))
           PERFORM UNTIL PTR > SLEN
              MOVE SPACES TO TOK
              UNSTRING SRC DELIMITED BY "," INTO TOK WITH POINTER PTR
              ADD 1 TO NN
              COMPUTE NUMS(NN) = FUNCTION NUMVAL-F(TOK)
           END-PERFORM.
       CHECK-STATUS.
           IF ST NOT = RM-CZT-STATUS-OK
              DISPLAY "FAIL status " ST " at row " ROWS " " FNAME
              ADD 1 TO FAILS
           END-IF.
       NEAR.
           COMPUTE DIFF = FUNCTION ABS(GOT - CB)
           IF DIFF > BOUND
              DISPLAY "FAIL value row " ROWS " " FNAME " " GOT " " CB
              ADD 1 TO FAILS
           END-IF.
       ROW-64.
           MOVE 2.220446049250313E-16 TO EPS
           MOVE 1 TO MAXSC
           IF SCALE > 1 MOVE SCALE TO MAXSC END-IF
           IF FNAME = "band_frequencies"
              MOVE LOWD TO LOW64 MOVE HIGHD TO HIGH64
              CALL STATIC "rm_czt_band_frequencies" USING BY VALUE LOW64 BY VALUE HIGH64
                 BY VALUE INCL BY REFERENCE BAND64 BY VALUE M BY REFERENCE DET
                 RETURNING ST
              PERFORM CHECK-STATUS
              COMPUTE BOUND = MAXSC * 8 * EPS
              PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
                 MOVE BAND64-V(I) TO GOT
                 MOVE WANT(I) TO CB
                 PERFORM NEAR
              END-PERFORM
           ELSE
              PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
                 MOVE NUMS(2 * I - 1) TO X64-RE(I) RX64-V(I)
                 MOVE NUMS(2 * I) TO X64-IM(I)
              END-PERFORM
              COMPUTE BOUND = MAXSC * 32 * (NX + 1) * (M + 1) * EPS
              MOVE STARTD TO START64 MOVE STEPD TO STEP64
              MOVE LOWD TO LOW64 MOVE HIGHD TO HIGH64
              MOVE RATED TO RATE64
              MOVE ARD TO A64-RE(1) MOVE AID TO A64-IM(1)
              MOVE WRD TO W64-RE(1) MOVE WID TO W64-IM(1)
              EVALUATE FNAME
                 WHEN "czt"
                    CALL STATIC "rm_czt_czt" USING BY REFERENCE X64
                       BY VALUE NXU BY VALUE START64 BY VALUE STEP64
                       BY REFERENCE OUT64 BY VALUE M BY REFERENCE SCR64
                       BY VALUE NSCR BY REFERENCE DET RETURNING ST
                 WHEN "czt_spiral"
                    CALL STATIC "rmcobol_czt_spiral" USING BY REFERENCE X64
                       BY VALUE NXU BY REFERENCE A64 W64
                       BY REFERENCE OUT64 BY VALUE M BY REFERENCE SCR64
                       BY VALUE NSCR BY REFERENCE DET RETURNING ST
                 WHEN "zoom_fft"
                    CALL STATIC "rm_czt_zoom_fft" USING BY REFERENCE RX64
                       BY VALUE NXU BY VALUE LOW64 BY VALUE HIGH64 BY VALUE RATE64
                       BY VALUE INCL BY REFERENCE OUT64 BY VALUE M
                       BY REFERENCE SCR64 BY VALUE NSCR BY REFERENCE DET
                       RETURNING ST
                 WHEN OTHER
                    DISPLAY "FAIL unknown function " FNAME
                    ADD 1 TO FAILS
                    MOVE 0 TO ST
              END-EVALUATE
              PERFORM CHECK-STATUS
              PERFORM CHECK-OUT-64
              IF FNAME = "czt"
                 CALL STATIC "rm_czt_czt_direct" USING BY REFERENCE X64
                    BY VALUE NXU BY VALUE START64 BY VALUE STEP64
                    BY REFERENCE OUT64 BY VALUE M BY REFERENCE DET
                    RETURNING ST
                 PERFORM CHECK-STATUS
                 PERFORM CHECK-OUT-64
              END-IF
           END-IF.
       CHECK-OUT-64.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
              MOVE OUT64-RE(I) TO GOT
              MOVE WANT(2 * I - 1) TO CB
              PERFORM NEAR
              MOVE OUT64-IM(I) TO GOT
              MOVE WANT(2 * I) TO CB
              PERFORM NEAR
           END-PERFORM.
       ROW-32.
           MOVE 1.1920929E-7 TO EPS
           MOVE 1 TO MAXSC
           IF SCALE > 1 MOVE SCALE TO MAXSC END-IF
           IF FNAME = "band_frequencies"
              MOVE LOWD TO LOW32 MOVE HIGHD TO HIGH32
              CALL STATIC "rmcobol_band_frequencies_f32" USING BY REFERENCE LOW32 BY REFERENCE HIGH32
                 BY VALUE INCL BY REFERENCE BAND32 BY VALUE M BY REFERENCE DET
                 RETURNING ST
              PERFORM CHECK-STATUS
              COMPUTE BOUND = MAXSC * 8 * EPS
              PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
                 MOVE BAND32-V(I) TO GOT
                 MOVE WANT(I) TO CB
                 PERFORM NEAR
              END-PERFORM
           ELSE
              PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
                 MOVE NUMS(2 * I - 1) TO X32-RE(I) RX32-V(I)
                 MOVE NUMS(2 * I) TO X32-IM(I)
              END-PERFORM
              COMPUTE BOUND = MAXSC * 32 * (NX + 1) * (M + 1) * EPS
              MOVE STARTD TO START32 MOVE STEPD TO STEP32
              MOVE LOWD TO LOW32 MOVE HIGHD TO HIGH32
              MOVE RATED TO RATE32
              MOVE ARD TO A32-RE(1) MOVE AID TO A32-IM(1)
              MOVE WRD TO W32-RE(1) MOVE WID TO W32-IM(1)
              EVALUATE FNAME
                 WHEN "czt"
                    CALL STATIC "rmcobol_czt_f32" USING BY REFERENCE X32
                       BY VALUE NXU BY REFERENCE START32 BY REFERENCE STEP32
                       BY REFERENCE OUT32 BY VALUE M BY REFERENCE SCR32
                       BY VALUE NSCR BY REFERENCE DET RETURNING ST
                 WHEN "czt_spiral"
                    CALL STATIC "rmcobol_czt_spiral_f32" USING BY REFERENCE X32
                       BY VALUE NXU BY REFERENCE A32 W32
                       BY REFERENCE OUT32 BY VALUE M BY REFERENCE SCR32
                       BY VALUE NSCR BY REFERENCE DET RETURNING ST
                 WHEN "zoom_fft"
                    CALL STATIC "rmcobol_zoom_fft_f32" USING BY REFERENCE RX32
                       BY VALUE NXU BY REFERENCE LOW32 BY REFERENCE HIGH32 BY REFERENCE RATE32
                       BY VALUE INCL BY REFERENCE OUT32 BY VALUE M
                       BY REFERENCE SCR32 BY VALUE NSCR BY REFERENCE DET
                       RETURNING ST
                 WHEN OTHER
                    DISPLAY "FAIL unknown function " FNAME
                    ADD 1 TO FAILS
                    MOVE 0 TO ST
              END-EVALUATE
              PERFORM CHECK-STATUS
              PERFORM CHECK-OUT-32
              IF FNAME = "czt"
                 CALL STATIC "rmcobol_czt_direct_f32" USING BY REFERENCE X32
                    BY VALUE NXU BY REFERENCE START32 BY REFERENCE STEP32
                    BY REFERENCE OUT32 BY VALUE M BY REFERENCE DET
                    RETURNING ST
                 PERFORM CHECK-STATUS
                 PERFORM CHECK-OUT-32
              END-IF
           END-IF.
       CHECK-OUT-32.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
              MOVE OUT32-RE(I) TO GOT
              MOVE WANT(2 * I - 1) TO CB
              PERFORM NEAR
              MOVE OUT32-IM(I) TO GOT
              MOVE WANT(2 * I) TO CB
              PERFORM NEAR
           END-PERFORM.

