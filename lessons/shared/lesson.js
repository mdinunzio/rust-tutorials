  // Reads a section's prose aloud with the system voice. Code blocks are skipped.
  let current = null;
  document.querySelectorAll("button.listen").forEach((btn) => {
    btn.addEventListener("click", () => {
      const wasPlaying = current === btn;
      speechSynthesis.cancel();
      if (current) current.textContent = "Listen";
      current = null;
      if (wasPlaying) return;

      const copy = btn.closest("section").cloneNode(true);
      copy.querySelectorAll("pre, button").forEach((el) => el.remove());
      const speech = new SpeechSynthesisUtterance(copy.textContent.replace(/\s+/g, " "));
      speech.rate = 1.05;
      speech.onend = () => { if (current === btn) { btn.textContent = "Listen"; current = null; } };
      current = btn;
      btn.textContent = "Stop";
      speechSynthesis.speak(speech);
    });
  });
