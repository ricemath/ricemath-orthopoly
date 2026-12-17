*> Body of struct rm_orthopoly_error. Copy this under a level-01 group.
*> C layout, with no slack bytes: uint64, uint64, int32, char[20], char[64].
*> The group is 104 bytes. Do not add SYNCHRONIZED; that would insert padding.
02 RM-ERR-VALUE BINARY-DOUBLE UNSIGNED.
02 RM-ERR-LIMIT BINARY-DOUBLE UNSIGNED.
02 RM-ERR-STATUS BINARY-LONG SIGNED.
02 RM-ERR-NAME PIC X(20).
02 RM-ERR-REASON PIC X(64).
