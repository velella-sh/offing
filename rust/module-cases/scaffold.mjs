export async function run(input, importOriginal) {
  switch (input) {
    case "version":
      return (await importOriginal("version.js")).VERSION;
    case "undefined":
      return undefined;
    default: {
      const error = new TypeError("unknown harness smoke operation");
      error.code = "SMOKE_INPUT";
      throw error;
    }
  }
}
