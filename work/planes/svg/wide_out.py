"""One plane at a time: wide_out.py <entry …>. The wide ones, on forms of our own (form.py)."""
import sys,out; sys.argv,A=sys.argv[:1],sys.argv[1:]; from small_out import put
D7="Shape: drawn for this app from measures, after Boeing's D6-58333, details after photos"; N='Landing gear and cargo doors left out.'
def ux():
    import aireuropa787 as M; W='measured on photos of EC-MMY, 2 February 2024 and 10 February 2025, left side, and EC-MIH, 26 January 2025, right side, and 14 September 2025, left side'; E="Letters and sign after the logo of the airline."
    put('EC-MMY-2025-02-10',M.draw('EC-MMY'),'UX','B788',D7,W,'2024-01-28','2025-08-15',near=[{"tail":"EC-MMY"}],also=E)
    put('EC-MIH-2025-09-14',M.draw('EC-MIH'),'UX','B788',D7,W,'2025-01-26','2026-05-29',near=[{"tail":"EC-MIH"}],also=E)
def ba787():
    import british787 as M
    put('G-ZBKN-2026-01-27',M.draw('G-ZBKN'),'BA','B789',D7,'measured on photos of G-ZBKN, 17 June 2025 and 27 January 2026, left side','2025-06-17','2026-02-15',near=[{"tail":"G-ZBKN"}],also='Letters, ribbon and arms after the logo of the airline.')
if __name__=='__main__':
    out.start()
    for a in A: globals()[a]()
