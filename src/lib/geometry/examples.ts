import type {
  ArcSectorState,
  CircleState,
  ConeState,
  CubeState,
  CuboidState,
  CylinderState,
  DistanceState,
  GeometryScreen,
  LineEquationState,
  MidpointState,
  RectangleState,
  SlopeState,
  SphereState,
  SquareState,
  TriangleAreaState,
  TriangleHeronState,
} from '../../types/calculator';
export {
  DEFAULT_TRIANGLE_AREA_STATE,
  DEFAULT_TRIANGLE_HERON_STATE,
  DEFAULT_RECTANGLE_STATE,
  DEFAULT_SQUARE_STATE,
  DEFAULT_CIRCLE_STATE,
  DEFAULT_ARC_SECTOR_STATE,
  DEFAULT_CUBE_STATE,
  DEFAULT_CUBOID_STATE,
  DEFAULT_CYLINDER_STATE,
  DEFAULT_CONE_STATE,
  DEFAULT_SPHERE_STATE,
  DEFAULT_DISTANCE_STATE,
  DEFAULT_MIDPOINT_STATE,
  DEFAULT_SLOPE_STATE,
  DEFAULT_LINE_EQUATION_STATE,
  GEOMETRY_LINE_FORM_LABELS,
} from './defaults';
import { buildGeometryStructuredDraft } from './serializer';

export function buildGeometryInputLatex(
  screen: GeometryScreen,
  state: {
    triangleArea: TriangleAreaState;
    triangleHeron: TriangleHeronState;
    rectangle: RectangleState;
    square: SquareState;
    circle: CircleState;
    arcSector: ArcSectorState;
    cube: CubeState;
    cuboid: CuboidState;
    cylinder: CylinderState;
    cone: ConeState;
    sphere: SphereState;
    distance: DistanceState;
    midpoint: MidpointState;
    slope: SlopeState;
    lineEquation: LineEquationState;
  },
) {
  return buildGeometryStructuredDraft(screen, state);
}
