import { Composition } from "remotion";
import { IvyPromo, totalFrames } from "./IvyPromo";

export const RemotionRoot: React.FC = () => (
  <Composition
    id="IvyPromo"
    component={IvyPromo}
    durationInFrames={totalFrames()}
    fps={30}
    width={1920}
    height={1080}
  />
);
