      *> rm_czt_detail: kind, argument name and reason text (100 bytes).
      *> COPY RMCZTDET REPLACING ==:TAG:== BY ==ERR-INFO==.
       01 :TAG:.
          05 :TAG:-KIND   BINARY-LONG.
          05 :TAG:-NAME   PIC X(32).
          05 :TAG:-REASON PIC X(64).
