import type { AngleUnit } from '../../types/calculator';

/**
 * The angle unit old Calculus computes in. The app-wide angle-unit setting was removed by G1 STRIP1 (2026-12-04);
 * radians match every Calculus golden case and History replay fixture. It lives on its own so the dormant Calculus
 * stand-in can read it without loading Calculus's state module at startup. Calculus leaves with OLD-CODE-REMOVAL.
 */
export const CALCULUS_ANGLE_UNIT: AngleUnit = 'rad';
