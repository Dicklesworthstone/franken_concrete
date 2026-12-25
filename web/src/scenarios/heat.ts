/**
 * Footings of two bridges over the Missouri, I-80 between Omaha and Council Bluffs and US 34 to the south of it, with
 * thermometers cast into them. They are the measured pours that the heat figure starts from.
 *
 * Every number is from `archive/twin/pour/`, which took them from the report "Iowa Mass Concrete for Bridge Foundations
 * Study, Phase II" (Iowa State University, 2014) and the air's temperature from NOAA. `heat.test.ts` holds them
 * to it.
 */
export interface Measured {
  id: string;
  road: string;
  pier: number;
  /** The day it was placed. */
  on: string;
  /** Feet. */
  thick: number;
  wide: number;
  /** Of the concrete when it was placed, and of the air as a mean over the days after, °F. */
  placed: number;
  air: number;
  /** The hottest its middle got, °F, and the hour. Two footings of a size, placed on the same day, have two. */
  peaks: number[];
  hours: number[];
  /** What the thermometer in the middle read every six hours, in tenths of °F. */
  curves: string[];
}
export const MEASURED: Measured[] = [
  { id: "i80-pier1-footing", road: "I-80", pier: 1, on: "2008-10-20", thick: 4.5, wide: 12, placed: 61, air: 49, peaks: [131.0], hours: [46], curves: ["636 734 995 1112 1193 1256 1292 1301 1310 1292 1283 1265 1247 1221 1203 1184 1166 1140 1121 1103 1086 1067 1049 1032 1023"] },
  { id: "i80-pier2-footing", road: "I-80", pier: 2, on: "2008-11-19", thick: 5, wide: 15, placed: 64, air: 30, peaks: [134.6], hours: [49], curves: ["645 698 960 1103 1211 1283 1328 1346 1346 1346 1337 1328 1310 1301 1283 1265 1247 1238 1220 1193 1175 1157 1148 1130 1112"] },
  { id: "i80-pier3-footing", road: "I-80", pier: 3, on: "2008-10-30", thick: 7.25, wide: 27, placed: 69, air: 57, peaks: [153.5], hours: [56.5], curves: ["691 761 1048 1210 1345 1444 1498 1526 1535 1535 1535 1536 1526 1517 1510 1510 1500 1493 1490 1480 1474 1470 1460 1450 1440"] },
  { id: "i80-pier4-footing", road: "I-80", pier: 4, on: "2008-11-04", thick: 5, wide: 15, placed: 69, air: 47, peaks: [142.0], hours: [40.5], curves: ["680 744 1041 1201 1321 1400 1420 1420 1410 1400 1380 1350 1330 1310 1280 1250 1229 1210 1190 1169 1149 1130 1110 1090 1070"] },
  { id: "i80-pier5-footing", road: "I-80", pier: 5, on: "2009-02-03", thick: 6.5, wide: 19, placed: 45, air: 30, peaks: [136.4], hours: [83], curves: ["518 545 636 817 996 1095 1176 1248 1301 1329 1347 1365 1364 1364 1364 1364 1364 1355 1355 1346 1345 1337 1328 1319 1310"] },
  { id: "i80-pier6-footing", road: "I-80", pier: 6, on: "2008-11-04", thick: 5.75, wide: 18, placed: 72, air: 49, peaks: [156.2], hours: [48], curves: ["734 807 1114 1275 1402 1491 1526 1544 1562 1544 1544 1526 1526 1508 1490 1488 1473 1436 1418 1401 1383 1346 1328 1311 1288"] },
  { id: "us34-pier2-footing-3", road: "US 34", pier: 2, on: "2012-03-02", thick: 5.5, wide: 12, placed: 55, air: 38, peaks: [129.2, 127.4], hours: [61.5, 63], curves: ["554 608 788 968 1076 1148 1202 1255 1274 1292 1292 1292 1274 1274 1256 1256 1223 1221 1202 1184 1166 1148 1130 1112 1094", "519 591 735 934 1041 1113 1167 1221 1257 1274 1274 1274 1274 1256 1256 1237 1220 1202 1184 1166 1148 1149 1131 1109 1075"] },
  { id: "us34-pier2-footing-1", road: "US 34", pier: 2, on: "2012-03-08", thick: 5.5, wide: 12, placed: 55, air: 49, peaks: [127.4, 129.2], hours: [62, 60.5], curves: ["519 608 753 969 1059 1131 1184 1221 1256 1274 1274 1274 1274 1256 1256 1238 1220 1202 1184 1166 1148 1130 1112 1094 1076", "554 626 789 987 1077 1148 1202 1257 1274 1292 1292 1292 1274 1274 1256 1256 1220 1219 1202 1183 1148 1148 1129 1094 1076"] },
  { id: "us34-pier3-footing-1", road: "US 34", pier: 3, on: "2012-04-11", thick: 6.5, wide: 15, placed: 64, air: 56, peaks: [143.6, 147.2], hours: [47.5, 46], curves: ["681 861 1113 1220 1311 1382 1400 1418 1436 1418 1418 1400 1400 1382 1382 1346 1328 1310 1292 1274 1256 1238 1220 1202 1184", "681 879 1131 1257 1347 1418 1437 1454 1472 1454 1436 1436 1435 1417 1400 1382 1382 1346 1346 1328 1310 1292 1274 1256 1236"] },
];
export const readings = (curve: string): [hour: number, f: number][] => curve.split(" ").map((v, i) => [i * 6, Number(v) / 10]);

/** What all of them were made of, pounds in a cubic yard. Of 627 lb of binder, half is slag and fly ash. */
export const MIX = { binder: 627, ash: 105, slag: 207, water: 264, swapped: 50 } as const;
/** The same binder with another share of its cement swapped, ash and slag in the proportion they had. */
export function mixOf(share: number) {
  const swapped = Math.round((MIX.binder * share * (MIX.ash + MIX.slag)) / (MIX.binder * MIX.swapped));
  const ash = Math.round((swapped * MIX.ash) / (MIX.ash + MIX.slag));
  return { cement: MIX.binder - swapped, ash, slag: swapped - ash };
}
/** What most specifications for mass concrete let the middle reach, °F. */
export const LIMIT = 160;
/** The colors of temperatures, °F, on the cut and beside the chart. */
export const RAMP: [f: number, color: string][] = [[20, "#0d1b3d"], [50, "#1f3a78"], [75, "#4b3f98"], [95, "#8a3a95"], [115, "#c93d74"], [132, "#ee6540"], [148, "#fba32c"], [160, "#ffd45e"], [185, "#fffbe6"]];
