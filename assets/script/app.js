import * as plausible from "./vendor/plausible/plausible.js";
import  "./index.js";
import "./preload.js";

plausible.init({
  domain: "remotehiro.com",
  endpoint: "/api/event",
});
