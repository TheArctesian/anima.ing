/** Latitude and longitude. */
export type Point = readonly [number, number];

/** Approximate centres of the places that providers and time zones name, in small letters with no accents. */
export const CITIES: Readonly<Record<string, Point>> = {
  // Europe
  amsterdam: [52, 5], athens: [38, 24], belgium: [50, 4], belgrade: [45, 20], berlin: [53, 13], brussels: [51, 4], bucharest: [44, 26], budapest: [47, 19],
  cardiff: [51, -3], copenhagen: [56, 13], dublin: [53, -6], falkenstein: [50, 12], finland: [60, 27], frankfurt: [50, 9], gravelines: [51, 2], helsinki: [60, 25],
  ireland: [53, -8], istanbul: [41, 29], kiev: [50, 31], kyiv: [50, 31], lisbon: [39, -9], london: [52, 0], luxembourg: [50, 6], madrid: [40, -4],
  manchester: [53, -2], milan: [45, 9], moscow: [56, 38], netherlands: [53, 7], norway: [60, 11], nuremberg: [49, 11], oslo: [60, 11], paris: [49, 2],
  prague: [50, 14], rome: [42, 12], roubaix: [51, 3], sofia: [43, 23], spain: [41, -1], stockholm: [59, 18], strasbourg: [49, 8], sweden: [61, 17],
  turin: [45, 8], vienna: [48, 16], warsaw: [52, 21], zurich: [47, 9],
  // North and South America
  anchorage: [61, -150], arizona: [33, -112], ashburn: [39, -77], atlanta: [34, -84], beauharnois: [45, -74], bogota: [5, -74], brazil: [-23, -47],
  'buenos aires': [-35, -58], calgary: [51, -114], california: [37, -122], 'n california': [37, -122], 'canada central': [46, -74], caracas: [10, -67],
  chicago: [42, -88], chile: [-33, -71], columbus: [40, -83], dallas: [33, -97], denver: [40, -105], detroit: [42, -83], edmonton: [54, -113],
  halifax: [45, -64], hillsboro: [46, -123], honolulu: [21, -158], illinois: [42, -88], iowa: [41, -96], 'las vegas': [36, -115], lima: [-12, -77],
  'los angeles': [34, -118], mexico: [20, -100], miami: [26, -80], montreal: [46, -74], 'new jersey': [41, -74], 'new york': [41, -74],
  ohio: [40, -83], oregon: [46, -120], panama: [9, -80], phoenix: [33, -112], quebec: [47, -71], richmond: [38, -77], 'salt lake city': [41, -112],
  'san francisco': [38, -122], 'san jose': [37, -122], santiago: [-33, -71], 'sao paulo': [-24, -47], seattle: [48, -122], 'silicon valley': [37, -122],
  'south carolina': [33, -80], texas: [29, -98], toronto: [44, -79], vancouver: [49, -123], 'vint hill': [39, -78], virginia: [38, -78],
  washington: [47, -120], winnipeg: [50, -97], wyoming: [41, -105],
  // Africa and the Middle East
  bahrain: [26, 51], cairo: [30, 31], 'cape town': [-34, 18], casablanca: [34, -8], dammam: [26, 50], doha: [25, 52], dubai: [25, 55],
  israel: [32, 35], jerusalem: [32, 35], johannesburg: [-26, 28], lagos: [6, 3], nairobi: [-1, 37], qatar: [25, 52], riyadh: [25, 47],
  'tel aviv': [32, 35], uae: [25, 55],
  // Asia and the Pacific
  adelaide: [-35, 139], auckland: [-37, 175], bangalore: [13, 78], bangkok: [14, 101], bengaluru: [13, 78], brisbane: [-27, 153], busan: [35, 129],
  calcutta: [23, 88], chennai: [13, 80], delhi: [29, 77], dhaka: [24, 90], 'ho chi minh': [11, 107], 'hong kong': [22, 114], hyderabad: [17, 78],
  jakarta: [-6, 107], karachi: [25, 67], kolkata: [23, 88], 'kuala lumpur': [3, 102], malaysia: [3, 102], manila: [15, 121], melbourne: [-38, 145],
  mumbai: [19, 73], 'new zealand': [-37, 175], osaka: [35, 136], perth: [-32, 116], pune: [19, 74], saigon: [11, 107], seoul: [38, 127],
  shanghai: [31, 121], singapore: [1, 104], sydney: [-34, 151], taipei: [25, 122], taiwan: [24, 120], thailand: [14, 101], tokyo: [36, 140],
};
