// Screenshots of the app at 1280x800 for comparison with the spec. Run on Linux:
//   nsh test App.test.tsx --target linux
// PNGs go to the task log directory outside the repository.
import { expect, open, test } from "nsh/test";

const dir = "/home/jason/.noop/work/T-13009-logs";

test("app scenario renders at 1280x800", async () => {
  const app = await open("./App.tsx", { width: 1280, height: 800 });
  expect(app.texts()).toContain("Acme Analytics");
  expect(app.texts()).toContain("#10200");
  await app.setViewport(1280, 800);
  await app.wait(300);
  await app.screenshot(`${dir}/nsh-overview.png`);
  await app.press("Export");
  await app.wait(300);
  await app.screenshot(`${dir}/nsh-menu.png`);
  await app.press("Export CSV");
  await app.press("Messages");
  await app.wait(300);
  await app.screenshot(`${dir}/nsh-messages.png`);
});
