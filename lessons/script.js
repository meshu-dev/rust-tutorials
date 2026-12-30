// The step-by-step Rust lessons.
//
// The text, code and boxes of every lesson are in lessons.json. Edit that file to change a lesson.
// index.html draws them with Alpine.js. This file moves between steps and works out what the
// draggable steps show.
//
// Each step in lessons.json has these fields:
//   say        the sentence shown above the example
//   code       the Rust excerpt, one string per line
//   highlight  line numbers to highlight, counting from 1 (an empty list highlights every line)
//   groups     the rows in the "memory" panel, each with a title and boxes
//   output     what the program prints, or "" for nothing
//   isError    true when the output is a compiler error
//   move       [from, to]: slide a value from one named box to another
//   slider     for steps you can drag; "run" names one of the SLIDERS below
//
// A box is written as [name, value, state]. The name may be "". The state is optional:
// "hot" (just changed), "ok" (allowed), "no" (not allowed) or "gone" (no longer there).

// ---------------------------------------------------------------------------
// 1. Draggable steps
// ---------------------------------------------------------------------------

/** A titled row of boxes in the memory panel. */
function group(title, ...boxes) {
  return { title, boxes };
}

function fizzbuzz(n) {
  if (n % 15 === 0) return "FizzBuzz";
  if (n % 3 === 0) return "Fizz";
  if (n % 5 === 0) return "Buzz";
  return String(n);
}

// Each function takes the slider's number and returns what to show.

function fizzbuzzExample(n) {
  const byThree = n % 3;
  const byFive = n % 5;

  // The line of the match arm that wins
  let armLine = 6;
  if (byThree === 0 && byFive === 0) armLine = 3;
  else if (byThree === 0) armLine = 4;
  else if (byFive === 0) armLine = 5;

  return {
    highlight: [2, armLine],
    groups: [
      group(
        "The pair being matched",
        ["n % 3", byThree, byThree === 0 ? "ok" : ""],
        ["n % 5", byFive, byFive === 0 ? "ok" : ""],
      ),
    ],
    output: `fizzbuzz(${n}) = "${fizzbuzz(n)}"`,
  };
}

function gradeExample(score) {
  let armLine = 5;
  let grade = "invalid";
  if (score >= 90 && score <= 100) {
    armLine = 2;
    grade = "A";
  } else if (score >= 80 && score <= 89) {
    armLine = 3;
    grade = "B";
  } else if (score < 80) {
    armLine = 4;
    grade = "C or below";
  }

  return {
    highlight: [armLine],
    groups: [
      group("score", ["score", score, "hot"]),
      group("grade", ["result", grade, grade === "invalid" ? "no" : "ok"]),
    ],
    output: `grade for ${score}: ${grade}`,
  };
}

function ageExample(age) {
  const fitsInU8 = age >= 0 && age <= 255;
  const isRealistic = age >= 0 && age <= 150;

  // A negative number fails the first check, so the second one never runs
  let limitCheck = ["150 or less", isRealistic ? "yes" : "no", isRealistic ? "ok" : "no"];
  if (age < 0) limitCheck = ["150 or less", "skipped", "gone"];

  let highlight = [4, 5];
  if (isRealistic) highlight = [2, 3, 4];
  else if (age < 0) highlight = [2, 3, 5];

  return {
    highlight,
    groups: [
      group("Checks", ["fits in u8", fitsInU8 ? "yes" : "no", fitsInU8 ? "ok" : "no"], limitCheck),
      group(
        "Returned",
        isRealistic ? ["Ok", age, "ok"] : ["Err", `OutOfRange(${age})`, "no"],
      ),
    ],
    output: isRealistic
      ? `"${age}" -> age ${age}`
      : `"${age}" -> error: ${age} is not a realistic age`,
  };
}

/** `stage` is how far along the iterator chain the slider is, from 0 to 4. */
function iteratorExample(stage) {
  const boxes = (values, state) => values.map((value) => ["", value, state]);
  const groups = [group("numbers", ...boxes([1, 2, 3, 4, 5, 6]))];

  if (stage >= 1) groups.push(group("after filter", ...boxes([3, 4, 5, 6], "ok")));
  if (stage >= 2) groups.push(group("after map", ...boxes(['"#3"', '"#4"', '"#5"', '"#6"'])));
  if (stage >= 3) groups.push(group("after take(3)", ...boxes(['"#3"', '"#4"', '"#5"'], "hot")));

  let output = "Picture only: nothing has run yet";
  if (stage === 0) output = "Nothing has run yet";
  if (stage === 4) output = 'chained: ["#3", "#4", "#5"]';

  return {
    // Stages 1 to 4 are lines 3 to 6 of the code
    highlight: stage === 0 ? [1, 2] : [stage + 2],
    groups,
    output,
  };
}

function threadsExample(threads) {
  const workers = Array.from({ length: threads }, (_, i) => [`thread ${i + 1}`, "1000"]);
  const total = threads * 1000;

  return {
    highlight: [1, 2],
    groups: [group("Each adds 1000", ...workers), group("Total", ["counter", total, "hot"])],
    output: `shared counter: ${total}`,
  };
}

/** The slider calculations, by the name that lessons.json uses for them. */
const SLIDERS = {
  fizzbuzz: fizzbuzzExample,
  grade: gradeExample,
  age: ageExample,
  iterator: iteratorExample,
  threads: threadsExample,
};

// ---------------------------------------------------------------------------
// 2. The player
// ---------------------------------------------------------------------------

const PLAY_DELAY_MS = 6000;

/** Shown until the lessons have loaded. */
const EMPTY_LESSON = { id: "", name: "", file: "", steps: [], recap: [] };
const EMPTY_EXAMPLE = { code: [], highlight: [], groups: [], output: "" };

/**
 * The state and actions behind index.html. Alpine redraws the page whenever the state changes,
 * so nothing here builds elements.
 */
function lessonPlayer() {
  return {
    lessons: [],
    loadError: "",

    // Where we are. A stepIndex equal to the number of steps means the recap.
    lessonIndex: 0,
    stepIndex: 0,

    sliderValue: 0,
    playTimer: null,

    /** Alpine calls this when the page opens. */
    async init() {
      try {
        const response = await fetch("lessons.json");
        if (!response.ok) throw new Error(`HTTP ${response.status}`);
        this.lessons = await response.json();
      } catch (error) {
        this.loadError = "The lessons could not be loaded. Reload the page to try again.";
        console.error(error);
        return;
      }
      this.openLessonFromAddress();
    },

    // --- What the page shows ------------------------------------------------

    get ready() {
      return this.lessons.length > 0;
    },
    get lesson() {
      return this.lessons[this.lessonIndex] || EMPTY_LESSON;
    },
    get step() {
      return this.lesson.steps[this.stepIndex]; // undefined on the recap
    },
    get isRecap() {
      return this.ready && this.stepIndex === this.lesson.steps.length;
    },
    get isStart() {
      return this.lessonIndex === 0 && this.stepIndex === 0;
    },
    get isLastLesson() {
      return this.lessonIndex === this.lessons.length - 1;
    },
    get isEnd() {
      return this.isLastLesson && this.isRecap;
    },
    /** One dot per step, plus one for the recap. */
    get dotCount() {
      return this.ready ? this.lesson.steps.length + 1 : 0;
    },
    get position() {
      if (!this.ready) return "";
      const step = this.isRecap ? "Recap" : `Step ${this.stepIndex + 1} of ${this.lesson.steps.length}`;
      return `${step} in ${this.lesson.file}`;
    },
    get sentence() {
      if (this.isRecap) return "Three things to keep from this lesson.";
      return this.step?.say || this.loadError;
    },
    /** The code, boxes and output on screen. Draggable steps work theirs out from the slider. */
    get example() {
      const step = this.step;
      if (!step) return EMPTY_EXAMPLE;
      if (!step.slider) return step;
      return { code: step.code, ...SLIDERS[step.slider.run](this.sliderValue) };
    },

    /** A new key makes Alpine draw a new box, which animates it in. */
    boxKey(group, [name, value], position) {
      return [group.title, name, position, value].join("|");
    },

    // --- Moving around ------------------------------------------------------

    openStep(stepIndex) {
      this.stopPlaying();
      this.showStep(stepIndex);
    },

    showStep(stepIndex) {
      this.stepIndex = stepIndex;
      this.sliderValue = this.step?.slider?.value ?? 0;

      // Wait for Alpine to draw the boxes before animating them
      const move = this.step?.move;
      if (move) this.$nextTick(() => this.animateMove(...move));
    },

    openLesson(lessonIndex) {
      this.stopPlaying();
      this.lessonIndex = lessonIndex;
      this.showStep(0);
      this.updateAddress();
    },

    /** Moves forward (1) or back (-1), crossing into other lessons. */
    go(direction) {
      let stepIndex = this.stepIndex + direction;

      if (stepIndex > this.lesson.steps.length) {
        if (this.isLastLesson) return;
        this.lessonIndex++;
        stepIndex = 0;
      }
      if (stepIndex < 0) {
        if (this.lessonIndex === 0) return;
        this.lessonIndex--;
        stepIndex = this.lesson.steps.length;
      }

      this.showStep(stepIndex);
      this.updateAddress();
    },

    /** For the Back and Next buttons and the arrow keys, which also stop playback. */
    move(direction) {
      this.stopPlaying();
      this.go(direction);
    },

    onKey(event) {
      // The arrow keys belong to the slider while it has focus
      if (event.target.type === "range") return;

      if (event.key === "ArrowRight") this.move(1);
      if (event.key === "ArrowLeft") this.move(-1);
    },

    /** Keeps the address in step with the lesson, so it can be bookmarked. */
    updateAddress() {
      history.replaceState(null, "", `#${this.lesson.id}`);
    },

    /** Opens the lesson named in the address, such as #ownership. */
    openLessonFromAddress() {
      const found = this.lessons.findIndex((lesson) => `#${lesson.id}` === location.hash);
      this.lessonIndex = found < 0 ? 0 : found;
      this.showStep(0);
    },

    // --- Playing ------------------------------------------------------------

    /** Steps forward on a timer until the lesson's recap. */
    togglePlaying() {
      if (this.playTimer) {
        this.stopPlaying();
        return;
      }
      this.playTimer = setInterval(() => {
        if (this.isRecap) this.stopPlaying();
        else this.go(1);
      }, PLAY_DELAY_MS);
    },

    stopPlaying() {
      clearInterval(this.playTimer);
      this.playTimer = null;
    },

    // --- Animation ----------------------------------------------------------

    /** Slides a value from its old owner's box to its new owner's. */
    animateMove(fromName, toName) {
      if (matchMedia("(prefers-reduced-motion: reduce)").matches) return;

      const find = (name) => this.$refs.view.querySelector(`[data-name="${name}"]`);
      const fromElement = find(fromName);
      const toElement = find(toName);
      if (!fromElement || !toElement) return;

      const from = fromElement.getBoundingClientRect();
      const to = toElement.getBoundingClientRect();

      toElement.animate(
        [
          { transform: `translate(${from.left - to.left}px,${from.top - to.top}px)` },
          { transform: "translate(0,-18px)", offset: 0.6 },
          { transform: "none" },
        ],
        { duration: 900, delay: 250, easing: "ease-in-out", fill: "backwards" },
      );
    },
  };
}

document.addEventListener("alpine:init", () => Alpine.data("lessonPlayer", lessonPlayer));
