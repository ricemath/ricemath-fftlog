*> struct rm_fftlog_detail: int32 kind, 32 bytes argument, 80 bytes reason.
*> Pass it BY REFERENCE as the last argument of each call.
       01 RM-DETAIL.
          05 RM-DETAIL-KIND      BINARY-LONG.
          05 RM-DETAIL-ARGUMENT  PIC X(32).
          05 RM-DETAIL-REASON    PIC X(80).
