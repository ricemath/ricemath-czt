      *> Given the independent mpmath rows of tests/sverif/generated/fresh_points.tsv,
      *> when COBOL calls the variance and phase extensions of the C library, then each
      *> value, variance and phase is within the bound of the row. Run from the repository root.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. TEST-FRESH-EXTENSIONS.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FIXTURES ASSIGN TO "tests/sverif/generated/fresh_points.tsv"
              ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD FIXTURES.
       01 FIX-LINE PIC X(8192).
       WORKING-STORAGE SECTION.
       COPY RMCZTST.
       COPY RMCZTDET REPLACING ==:TAG:== BY ==DET==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==X64== ==:N:== BY ==32==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SIG64== ==:N:== BY ==32==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==OUT64== ==:N:== BY ==32==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==SCR64== ==:N:== BY ==4096==.
       COPY RMCZTC64 REPLACING ==:TAG:== BY ==AV64== ==:N:== BY ==1==.
       COPY RMCZTV64 REPLACING ==:TAG:== BY ==VAR64== ==:N:== BY ==32==.
       COPY RMCZTV64 REPLACING ==:TAG:== BY ==VV64== ==:N:== BY ==1==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==X32== ==:N:== BY ==32==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==SIG32== ==:N:== BY ==32==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==OUT32== ==:N:== BY ==32==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==SCR32== ==:N:== BY ==4096==.
       COPY RMCZTC32 REPLACING ==:TAG:== BY ==AV32== ==:N:== BY ==1==.
       COPY RMCZTV32 REPLACING ==:TAG:== BY ==VAR32== ==:N:== BY ==32==.
       COPY RMCZTV32 REPLACING ==:TAG:== BY ==VV32== ==:N:== BY ==1==.
       01 RX32.
          05 RX32-V COMP-1 OCCURS 32 TIMES.
       01 RSG32.
          05 RSG32-V COMP-1 OCCURS 32 TIMES.
       01 PH32.
          05 PH32-V COMP-1 OCCURS 2 TIMES.
       01 START32 COMP-1.
       01 STEP32 COMP-1.
       01 LOW32 COMP-1.
       01 HIGH32 COMP-1.
       01 RATE32 COMP-1.
       01 RX64.
          05 RX64-V COMP-2 OCCURS 32 TIMES.
       01 RSG64.
          05 RSG64-V COMP-2 OCCURS 32 TIMES.
       01 PH64.
          05 PH64-V COMP-2 OCCURS 2 TIMES.
       01 START64 COMP-2.
       01 STEP64 COMP-2.
       01 LOW64 COMP-2.
       01 HIGH64 COMP-2.
       01 RATE64 COMP-2.
       01 F1 PIC X(32).
       01 F2 PIC X(4096).
       01 F3 PIC X(4096).
       01 F4 PIC X(64).
       01 F5 PIC X(64).
       01 AG1 PIC X(2048).
       01 AG2 PIC X(2048).
       01 AG3 PIC X(2048).
       01 AG4 PIC X(2048).
       01 AG5 PIC X(2048).
       01 FNAME PIC X(32).
       01 SRC PIC X(4096).
       01 TOK PIC X(64).
       01 NUMS COMP-2 OCCURS 256 TIMES.
       01 SIGS COMP-2 OCCURS 256 TIMES.
       01 WANT COMP-2 OCCURS 256 TIMES.
       01 NN BINARY-LONG.
       01 PTR BINARY-LONG.
       01 SLEN BINARY-LONG.
       01 NX BINARY-LONG.
       01 NXU UNSIGNED-LONG.
       01 M UNSIGNED-LONG.
       01 NSCR UNSIGNED-LONG VALUE 4096.
       01 ONEU UNSIGNED-LONG VALUE 1.
       01 INCL BINARY-LONG VALUE 0.
       01 ST BINARY-LONG.
       01 I BINARY-LONG.
       01 J BINARY-LONG.
       01 ROWS BINARY-LONG VALUE 0.
       01 PHASES BINARY-LONG VALUE 0.
       01 FAILS BINARY-LONG VALUE 0.
       01 EOF-FLAG PIC X VALUE "N".
       01 SCALE COMP-2.
       01 MAXSC COMP-2.
       01 EPS COMP-2 VALUE 2.220446049250313E-16.
       01 BOUND COMP-2.
       01 GOT COMP-2.
       01 CB COMP-2.
       01 DIFF COMP-2.
       01 STARTD COMP-2.
       01 STEPD COMP-2.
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
           IF ROWS < 100 OR PHASES < 20
              DISPLAY "FAIL fresh extension coverage " ROWS " " PHASES
              ADD 1 TO FAILS
           END-IF
           IF FAILS = 0
              DISPLAY "COBOL: " ROWS " variance rows and " PHASES
                 " phase rows PASS against mpmath"
           ELSE
              DISPLAY "COBOL fresh extensions: " FAILS " checks FAILED"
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
           IF FNAME NOT = "czt_u" AND "frft_u" AND "dtft_band_u"
              AND "dtft_band_real_u" AND "zoom_fft_u" AND "amplitude_phase_u"
              EXIT PARAGRAPH
           END-IF
           COMPUTE SCALE = FUNCTION NUMVAL-F(F5)
           MOVE 1 TO MAXSC
           IF SCALE > 1 MOVE SCALE TO MAXSC END-IF
           MOVE SPACES TO AG1 AG2 AG3 AG4 AG5
           UNSTRING F2 DELIMITED BY ";"
              INTO AG1 AG2 AG3 AG4 AG5
           MOVE F3 TO SRC
           PERFORM PARSE-LIST
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NN
              MOVE NUMS(I) TO WANT(I)
           END-PERFORM
           IF FNAME = "amplitude_phase_u"
              PERFORM PHASE-ROW
              EXIT PARAGRAPH
           END-IF
           COMPUTE STARTD = FUNCTION NUMVAL-F(AG1)
           COMPUTE STEPD = FUNCTION NUMVAL-F(AG2)
           COMPUTE M = FUNCTION NUMVAL-F(AG3)
           MOVE AG4 TO SRC
           PERFORM PARSE-LIST
           COMPUTE NX = NN / 2
           MOVE NX TO NXU
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
              MOVE NUMS(2 * I - 1) TO X64-RE(I) RX64-V(I)
              MOVE NUMS(2 * I) TO X64-IM(I)
           END-PERFORM
           MOVE AG5 TO SRC
           PERFORM PARSE-LIST
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
              MOVE NUMS(2 * I - 1) TO SIG64-RE(I) RSG64-V(I)
              MOVE NUMS(2 * I) TO SIG64-IM(I)
           END-PERFORM
           MOVE STARTD TO START64 MOVE STEPD TO STEP64
           MOVE STARTD TO LOW64
           COMPUTE HIGH64 = STARTD + M * STEPD
           MOVE 1 TO RATE64
           EVALUATE FNAME
              WHEN "czt_u"
                 CALL STATIC "rm_czt_czt_u" USING BY REFERENCE X64 BY VALUE NXU
                    BY REFERENCE SIG64 BY VALUE NXU BY VALUE START64 BY VALUE STEP64
                    BY REFERENCE OUT64 BY VALUE M BY REFERENCE VAR64 BY VALUE M
                    BY REFERENCE SCR64 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "frft_u"
                 CALL STATIC "rm_czt_frft_u" USING BY REFERENCE X64 BY VALUE NXU
                    BY REFERENCE SIG64 BY VALUE NXU BY VALUE STEP64
                    BY REFERENCE OUT64 BY VALUE M BY REFERENCE VAR64 BY VALUE M
                    BY REFERENCE SCR64 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "dtft_band_u"
                 CALL STATIC "rm_czt_dtft_band_u" USING BY REFERENCE X64 BY VALUE NXU
                    BY REFERENCE SIG64 BY VALUE NXU BY VALUE START64 BY VALUE STEP64
                    BY REFERENCE OUT64 BY VALUE M BY REFERENCE VAR64 BY VALUE M
                    BY REFERENCE SCR64 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "dtft_band_real_u"
                 CALL STATIC "rm_czt_dtft_band_real_u" USING BY REFERENCE RX64 BY VALUE NXU
                    BY REFERENCE RSG64 BY VALUE NXU BY VALUE START64 BY VALUE STEP64
                    BY REFERENCE OUT64 BY VALUE M BY REFERENCE VAR64 BY VALUE M
                    BY REFERENCE SCR64 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "zoom_fft_u"
                 CALL STATIC "rm_czt_zoom_fft_u" USING BY REFERENCE RX64 BY VALUE NXU
                    BY REFERENCE RSG64 BY VALUE NXU BY VALUE LOW64 BY VALUE HIGH64
                    BY VALUE RATE64 BY VALUE INCL BY REFERENCE OUT64 BY VALUE M
                    BY REFERENCE VAR64 BY VALUE M BY REFERENCE SCR64
                    BY VALUE NSCR BY REFERENCE DET RETURNING ST
           END-EVALUATE
           PERFORM CHECK-STATUS
           COMPUTE BOUND = MAXSC * 32 * (NX + 1) * (M + 1) * EPS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
              MOVE OUT64-RE(I) TO GOT
              MOVE WANT(2 * I - 1) TO CB
              PERFORM NEAR
              MOVE OUT64-IM(I) TO GOT
              MOVE WANT(2 * I) TO CB
              PERFORM NEAR
              COMPUTE J = 2 * M + 3 * I - 2
              MOVE VAR64-RE(I) TO GOT
              MOVE WANT(J) TO CB
              PERFORM NEAR
              MOVE VAR64-IM(I) TO GOT
              MOVE WANT(J + 1) TO CB
              PERFORM NEAR
              MOVE VAR64-COV(I) TO GOT
              MOVE WANT(J + 2) TO CB
              PERFORM NEAR
           END-PERFORM
           PERFORM REPLAY32
           ADD 1 TO ROWS.
       REPLAY32.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NX
              MOVE X64-RE(I) TO X32-RE(I) RX32-V(I)
              MOVE X64-IM(I) TO X32-IM(I)
              MOVE SIG64-RE(I) TO SIG32-RE(I) RSG32-V(I)
              MOVE SIG64-IM(I) TO SIG32-IM(I)
           END-PERFORM
           MOVE START64 TO START32 MOVE STEP64 TO STEP32
           MOVE LOW64 TO LOW32 MOVE HIGH64 TO HIGH32
           MOVE RATE64 TO RATE32
           EVALUATE FNAME
              WHEN "czt_u"
                 CALL STATIC "rmcobol_czt_u_f32" USING BY REFERENCE X32 BY VALUE NXU
                    BY REFERENCE SIG32 BY VALUE NXU BY REFERENCE START32 BY REFERENCE STEP32
                    BY REFERENCE OUT32 BY VALUE M BY REFERENCE VAR32 BY VALUE M
                    BY REFERENCE SCR32 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "frft_u"
                 CALL STATIC "rmcobol_frft_u_f32" USING BY REFERENCE X32 BY VALUE NXU
                    BY REFERENCE SIG32 BY VALUE NXU BY REFERENCE STEP32
                    BY REFERENCE OUT32 BY VALUE M BY REFERENCE VAR32 BY VALUE M
                    BY REFERENCE SCR32 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "dtft_band_u"
                 CALL STATIC "rmcobol_dtft_band_u_f32" USING BY REFERENCE X32 BY VALUE NXU
                    BY REFERENCE SIG32 BY VALUE NXU BY REFERENCE START32 BY REFERENCE STEP32
                    BY REFERENCE OUT32 BY VALUE M BY REFERENCE VAR32 BY VALUE M
                    BY REFERENCE SCR32 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "dtft_band_real_u"
                 CALL STATIC "rmcobol_dtft_band_real_u_f32" USING BY REFERENCE RX32 BY VALUE NXU
                    BY REFERENCE RSG32 BY VALUE NXU BY REFERENCE START32 BY REFERENCE STEP32
                    BY REFERENCE OUT32 BY VALUE M BY REFERENCE VAR32 BY VALUE M
                    BY REFERENCE SCR32 BY VALUE NSCR BY REFERENCE DET
                    RETURNING ST
              WHEN "zoom_fft_u"
                 CALL STATIC "rmcobol_zoom_fft_u_f32" USING BY REFERENCE RX32 BY VALUE NXU
                    BY REFERENCE RSG32 BY VALUE NXU BY REFERENCE LOW32 BY REFERENCE HIGH32
                    BY REFERENCE RATE32 BY VALUE INCL BY REFERENCE OUT32 BY VALUE M
                    BY REFERENCE VAR32 BY VALUE M BY REFERENCE SCR32
                    BY VALUE NSCR BY REFERENCE DET RETURNING ST
           END-EVALUATE
           PERFORM CHECK-STATUS
           COMPUTE BOUND = MAXSC * 32 * (NX + 1) * (M + 1) * (2 ** -23)
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > M
              MOVE OUT32-RE(I) TO GOT
              MOVE WANT(2 * I - 1) TO CB
              PERFORM NEAR
              MOVE OUT32-IM(I) TO GOT
              MOVE WANT(2 * I) TO CB
              PERFORM NEAR
              COMPUTE J = 2 * M + 3 * I - 2
              MOVE VAR32-RE(I) TO GOT
              MOVE WANT(J) TO CB
              PERFORM NEAR
              MOVE VAR32-IM(I) TO GOT
              MOVE WANT(J + 1) TO CB
              PERFORM NEAR
              MOVE VAR32-COV(I) TO GOT
              MOVE WANT(J + 2) TO CB
              PERFORM NEAR
           END-PERFORM.
       PHASE-ROW.
           COMPUTE AV64-RE(1) = FUNCTION NUMVAL-F(AG1)
           COMPUTE AV64-IM(1) = FUNCTION NUMVAL-F(AG2)
           COMPUTE VV64-RE(1) = FUNCTION NUMVAL-F(AG3)
           COMPUTE VV64-IM(1) = FUNCTION NUMVAL-F(AG4)
           COMPUTE VV64-COV(1) = FUNCTION NUMVAL-F(AG5)
           CALL STATIC "rmcobol_amplitude_phase_u" USING BY REFERENCE AV64
              BY REFERENCE VV64 BY REFERENCE PH64 BY REFERENCE PH64-V(2)
              BY REFERENCE DET RETURNING ST
           PERFORM CHECK-STATUS
           COMPUTE BOUND = 64 * EPS
           MOVE PH64-V(1) TO GOT
           MOVE WANT(1) TO CB
           PERFORM NEAR
           MOVE PH64-V(2) TO GOT
           MOVE WANT(2) TO CB
           PERFORM NEAR
           MOVE AV64-RE(1) TO AV32-RE(1)
           MOVE AV64-IM(1) TO AV32-IM(1)
           MOVE VV64-RE(1) TO VV32-RE(1)
           MOVE VV64-IM(1) TO VV32-IM(1)
           MOVE VV64-COV(1) TO VV32-COV(1)
           CALL STATIC "rmcobol_amplitude_phase_u_f32" USING BY REFERENCE AV32
              BY REFERENCE VV32 BY REFERENCE PH32 BY REFERENCE PH32-V(2)
              BY REFERENCE DET RETURNING ST
           PERFORM CHECK-STATUS
           COMPUTE BOUND = 64 * (2 ** -23)
           MOVE PH32-V(1) TO GOT MOVE WANT(1) TO CB
           PERFORM NEAR
           MOVE PH32-V(2) TO GOT MOVE WANT(2) TO CB
           PERFORM NEAR
           ADD 1 TO PHASES.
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
