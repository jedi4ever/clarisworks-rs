// The yellow progress bar: the step and the seconds since the request started.

export class StatusBar {
  constructor(box, text, win = window) {
    this.box = box;
    this.text = text;
    this.win = win;
    this.started = 0;
    this.ticker = null;
  }

  /** Starts timing the next request from zero. */
  reset() {
    this.started = 0;
  }

  /** Shows `text` with the elapsed time, or hides the bar when `text` is empty. */
  show(text) {
    this.win.clearInterval(this.ticker);
    this.box.hidden = !text;
    if (!text) {
      return;
    }
    this.started = this.started || performance.now();
    const draw = () => {
      this.text.textContent = `${text}… ${((performance.now() - this.started) / 1000).toFixed(1)} s`;
    };
    draw();
    this.ticker = this.win.setInterval(draw, 200);
  }
}
