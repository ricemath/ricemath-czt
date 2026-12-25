      *> Table of rm_czt_variance32: real part, imaginary part, covariance.
      *> COPY RMCZTV32 REPLACING ==:TAG:== BY ==V== ==:N:== BY ==8==.
       01 :TAG:.
          05 :TAG:-ITEM OCCURS :N: TIMES.
             10 :TAG:-RE  COMP-1.
             10 :TAG:-IM  COMP-1.
             10 :TAG:-COV COMP-1.
