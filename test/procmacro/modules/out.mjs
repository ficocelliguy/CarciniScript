export class Point {
  constructor($0, $1, $2) {
    this.x = $0;
    this.y = $1;
    this.label = $2;
  }
  get_x() {
    return this.x;
  }
  get_y() {
    return this.y;
  }
  get_label() {
    return this.label;
  }
  static getter_names() {
    return ["get_x", "get_y", "get_label"];
  }
}

export function main() {
  const p = new Point(3, 4, "origin");
  κσ.$println(`${p.get_x()} ${p.get_y()} ${p.get_label()}`);
  κσ.$println(`${κσ.$dbgVec(Point.getter_names(), κσ.$dbgStr)}`);
  κσ.$println(`${("HELLO THERE!")}`);
}

