import { getMatches } from "@tauri-apps/plugin-cli";
import { createLogger } from "./logging";

const matches = await getMatches();

const forceAPI = matches.args.api?.value

const log = createLogger({ name: "API", debugColor: "blue" })

const useProductionAPI = (forceAPI == "prod" ? true : forceAPI == "dev" ? false : null) ?? import.meta.env.PROD;

export const BASE_API_URL = useProductionAPI ? "https://soundboard.ddemile.me/api" : "http://localhost:4444"

log(`Using ${useProductionAPI ? "production" : "development"} API`)