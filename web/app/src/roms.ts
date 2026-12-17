interface Rom {
  name: string;
  path: string;
  author: string | null;
  author_url: string | null;
  source: string | null;
}

const roms: Rom[] = [
  {
    name: "Slippery Slope",
    path: "roms/slipperyslope.ch8",
    author: "JohnEarnest",
    author_url: "https://beyondloom.com/",
    source:
      "https://github.com/JohnEarnest/chip8Archive/tree/master/src/slipperyslope",
  },
  {
    name: "Flight Runner",
    path: "roms/flightrunner.ch8",
    author: "TodPunk",
    author_url: "https://github.com/TodPunk/",
    source:
      "https://github.com/JohnEarnest/chip8Archive/tree/master/src/flightrunner",
  },
];

export default roms;
