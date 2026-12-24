/- Prints everything each main theorem rests on. `check.sh` compares the output with `axioms.expected`. -/
import Trial.RadMul
import Trial.ExpSeries
import Trial.RoundShr
import Trial.MulBasecase
#print axioms RoundShr.round_shr_spec
#print axioms RadMul.rad_mul_spec
#print axioms ExpSeries.exp_series_spec
#print axioms MulBasecase.mul_basecase_into_spec
