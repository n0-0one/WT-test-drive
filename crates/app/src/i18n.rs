//! UI translations. Column order follows `LANGS`.
//! English and Polish were written by hand; the other languages are best-effort
//! translations and can be corrected in this table.

use std::collections::HashMap;
use std::sync::OnceLock;

/// (code, native name, datamine `units.csv` column used for vehicle names, needs font)
pub const LANGS: [(&str, &str, &str, Script); 12] = [
    ("en", "English", "English", Script::Latin),
    ("ru", "Русский", "Russian", Script::Latin),
    ("zh", "中文", "Chinese", Script::Cjk(CjkFont::Chinese)),
    ("ja", "日本語", "Japanese", Script::Cjk(CjkFont::Japanese)),
    ("ko", "한국어", "Korean", Script::Cjk(CjkFont::Korean)),
    ("de", "Deutsch", "German", Script::Latin),
    ("es", "Español", "Spanish", Script::Latin),
    ("pl", "Polski", "Polish", Script::Latin),
    ("pt", "Português (Brasil)", "Portuguese", Script::Latin),
    ("tr", "Türkçe", "Turkish", Script::Latin),
    ("uk", "Українська", "Ukrainian", Script::Latin),
    ("ar", "العربية", "English", Script::Arabic),
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CjkFont {
    Chinese,
    Japanese,
    Korean,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Script {
    /// Latin, Cyrillic: covered by egui's bundled fonts.
    Latin,
    Cjk(CjkFont),
    Arabic,
}

#[rustfmt::skip]
static TABLE: &[(&str, [&str; 12])] = &[
    ("mode_ground", ["Ground", "Наземная", "地面", "陸上", "지상", "Boden", "Terrestre", "Lądowe", "Terrestre", "Kara", "Наземна", "بري"]),
    ("mode_naval", ["Naval", "Флот", "海军", "海軍", "해군", "Marine", "Naval", "Morskie", "Naval", "Deniz", "Флот", "بحري"]),
    ("mode_air", ["Air", "Авиация", "空军", "航空機", "항공기", "Luft", "Aire", "Lotnictwo", "Aéreo", "Hava", "Авіація", "جوي"]),
    ("mode_heli", ["Helicopter", "Вертолёт", "直升机", "ヘリコプター", "헬리콥터", "Hubschrauber", "Helicóptero", "Śmigłowiec", "Helicóptero", "Helikopter", "Гелікоптер", "مروحية"]),
    ("mode_duel", ["Air Duel", "Воздушная дуэль", "空中对决", "空中戦", "공중전", "Luftduell", "Duelo aéreo", "Pojedynek", "Duelo aéreo", "Hava düellosu", "Повітряна дуель", "مبارزة جوية"]),
    ("mode_sam", ["SAM Evasion", "Уклонение от ЗРК", "躲避防空导弹", "SAM回避", "SAM 회피", "SAM-Ausweichen", "Evasión SAM", "Unikanie SAM", "Evasão SAM", "SAM'dan kaçış", "Ухилення від ЗРК", "تفادي الصواريخ"]),
    ("sec_vehicle", ["Vehicle", "Техника", "载具", "車両", "차량", "Fahrzeug", "Vehículo", "Pojazd", "Veículo", "Araç", "Техніка", "المركبة"]),
    ("sec_loadout", ["Loadout", "Вооружение", "挂载", "兵装", "무장", "Bewaffnung", "Armamento", "Uzbrojenie", "Armamento", "Mühimmat", "Озброєння", "التسليح"]),
    ("sec_map", ["Map and spawn", "Карта и старт", "地图与出生点", "マップと出撃", "맵과 출격", "Karte und Start", "Mapa y salida", "Mapa i start", "Mapa e início", "Harita ve başlangıç", "Карта і старт", "الخريطة والانطلاق"]),
    ("sec_targets", ["Targets", "Цели", "目标", "標的", "표적", "Ziele", "Objetivos", "Cele", "Alvos", "Hedefler", "Цілі", "الأهداف"]),
    ("sec_env", ["Time and weather", "Время и погода", "时间与天气", "時間と天候", "시간과 날씨", "Zeit und Wetter", "Hora y clima", "Pora i pogoda", "Hora e clima", "Zaman ve hava", "Час і погода", "الوقت والطقس"]),
    ("sec_exp", ["Experimental", "Экспериментальное", "实验性", "実験的", "실험적", "Experimentell", "Experimental", "Eksperymentalne", "Experimental", "Deneysel", "Експериментальне", "تجريبي"]),
    ("sec_duel", ["Enemies", "Противники", "敌机", "敵機", "적기", "Gegner", "Enemigos", "Przeciwnicy", "Inimigos", "Düşmanlar", "Противники", "الأعداء"]),
    ("sec_sam", ["SAM site", "Позиция ЗРК", "防空阵地", "SAMサイト", "SAM 진지", "SAM-Stellung", "Sitio SAM", "Stanowisko SAM", "Sítio SAM", "SAM mevzisi", "Позиція ЗРК", "موقع الصواريخ"]),
    ("search", ["Search…", "Поиск…", "搜索…", "検索…", "검색…", "Suchen…", "Buscar…", "Szukaj…", "Buscar…", "Ara…", "Пошук…", "بحث…"]),
    ("all_countries", ["All nations", "Все нации", "所有国家", "全ての国", "모든 국가", "Alle Nationen", "Todas las naciones", "Wszystkie nacje", "Todas as nações", "Tüm uluslar", "Усі нації", "كل الدول"]),
    ("all_ranks", ["All ranks", "Все ранги", "所有等级", "全ランク", "모든 등급", "Alle Ränge", "Todos los rangos", "Wszystkie rangi", "Todas as patentes", "Tüm rütbeler", "Усі ранги", "كل الرتب"]),
    ("show_hidden", ["Show hidden and AI units", "Показать скрытую и ИИ-технику", "显示隐藏与AI单位", "非表示・AI車両も表示", "숨김/AI 유닛 표시", "Versteckte und KI-Einheiten zeigen", "Mostrar ocultos e IA", "Pokaż ukryte i jednostki AI", "Mostrar ocultos e IA", "Gizli ve YZ birimlerini göster", "Показати приховану й ШІ-техніку", "إظهار الوحدات المخفية والآلية"]),
    ("no_vehicle", ["Pick a vehicle from the list", "Выберите технику из списка", "从列表中选择载具", "リストから車両を選択", "목록에서 차량 선택", "Wähle ein Fahrzeug aus der Liste", "Elige un vehículo de la lista", "Wybierz pojazd z listy", "Escolha um veículo da lista", "Listeden bir araç seç", "Оберіть техніку зі списку", "اختر مركبة من القائمة"]),
    ("rank", ["Rank", "Ранг", "等级", "ランク", "등급", "Rang", "Rango", "Ranga", "Patente", "Rütbe", "Ранг", "الرتبة"]),
    ("preset", ["Weapon preset", "Набор вооружения", "武器预设", "兵装プリセット", "무장 프리셋", "Waffen-Preset", "Preset de armas", "Zestaw uzbrojenia", "Predefinição de armas", "Silah ön ayarı", "Набір озброєння", "إعداد الأسلحة"]),
    ("default", ["Default", "По умолчанию", "默认", "デフォルト", "기본값", "Standard", "Predeterminado", "Domyślne", "Padrão", "Varsayılan", "Типово", "افتراضي"]),
    ("ammo_slot", ["Shell slot {0}", "Снаряд {0}", "弹药 {0}", "弾薬 {0}", "탄약 {0}", "Munition {0}", "Munición {0}", "Pocisk {0}", "Munição {0}", "Mühimmat {0}", "Снаряд {0}", "الذخيرة {0}"]),
    ("custom_ammo", ["Custom ammo", "Свой боекомплект", "自定义弹药", "弾薬を指定", "탄약 직접 지정", "Eigene Munition", "Munición personalizada", "Własna amunicja", "Munição personalizada", "Özel mühimmat", "Свій боєкомплект", "ذخيرة مخصصة"]),
    ("count", ["Count", "Количество", "数量", "数", "수량", "Anzahl", "Cantidad", "Liczba", "Quantidade", "Adet", "Кількість", "العدد"]),
    ("none", ["None", "Нет", "无", "なし", "없음", "Keine", "Ninguno", "Brak", "Nenhum", "Yok", "Немає", "لا شيء"]),
    ("map", ["Map", "Карта", "地图", "マップ", "맵", "Karte", "Mapa", "Mapa", "Mapa", "Harita", "Карта", "الخريطة"]),
    ("spawn_base", ["Map default start", "Старт по умолчанию", "地图默认出生", "マップ既定の出撃", "맵 기본 출격", "Standardstart der Karte", "Salida por defecto", "Domyślny start mapy", "Início padrão do mapa", "Haritanın varsayılan başlangıcı", "Типовий старт мапи", "الانطلاق الافتراضي"]),
    ("spawn_air", ["Start in the air", "Старт в воздухе", "空中出生", "空中スタート", "공중 출격", "Start in der Luft", "Salida en el aire", "Start w powietrzu", "Início no ar", "Havada başla", "Старт у повітрі", "الانطلاق في الجو"]),
    ("altitude", ["Altitude (m)", "Высота (м)", "高度 (米)", "高度 (m)", "고도 (m)", "Höhe (m)", "Altitud (m)", "Wysokość (m)", "Altitude (m)", "İrtifa (m)", "Висота (м)", "الارتفاع (م)"]),
    ("spawn_runway", ["runway", "ВПП", "跑道", "滑走路", "활주로", "Startbahn", "pista", "pas startowy", "pista", "pist", "ЗПС", "مدرج"]),
    ("spawn_carrier", ["carrier", "авианосец", "航母", "空母", "항공모함", "Träger", "portaaviones", "lotniskowiec", "porta-aviões", "uçak gemisi", "авіаносець", "حاملة طائرات"]),
    ("spawn_water", ["water", "вода", "水面", "水上", "수상", "Wasser", "agua", "woda", "água", "su", "вода", "ماء"]),
    ("spawn_in_air", ["in air", "в воздухе", "空中", "空中", "공중", "in der Luft", "en el aire", "w powietrzu", "no ar", "havada", "у повітрі", "في الجو"]),
    ("spawn_ground", ["ground", "земля", "地面", "地上", "지상", "Boden", "tierra", "ziemia", "terra", "kara", "земля", "أرض"]),
    ("t_ground", ["Ground targets", "Наземные цели", "地面目标", "地上標的", "지상 표적", "Bodenziele", "Objetivos terrestres", "Cele naziemne", "Alvos terrestres", "Kara hedefleri", "Наземні цілі", "أهداف برية"]),
    ("t_air", ["Enemy aircraft", "Вражеская авиация", "敌方飞机", "敵航空機", "적 항공기", "Feindflugzeuge", "Aviones enemigos", "Wrogie samoloty", "Aeronaves inimigas", "Düşman uçakları", "Ворожа авіація", "طائرات معادية"]),
    ("t_naval", ["Enemy ships", "Вражеские корабли", "敌方舰船", "敵艦", "적 함선", "Feindschiffe", "Barcos enemigos", "Wrogie okręty", "Navios inimigos", "Düşman gemileri", "Ворожі кораблі", "سفن معادية"]),
    ("t_keep", ["Keep the map's mix", "Как на карте", "保持地图默认", "マップのまま", "맵 기본 유지", "Wie auf der Karte", "Mantener los del mapa", "Jak na mapie", "Manter os do mapa", "Haritadaki gibi", "Як на мапі", "كما في الخريطة"]),
    ("t_count", ["Number of ground targets (0 = all)", "Число наземных целей (0 = все)", "地面目标数量 (0=全部)", "地上標的の数 (0=全部)", "지상 표적 수 (0=전부)", "Anzahl Bodenziele (0 = alle)", "Número de objetivos (0 = todos)", "Liczba celów naziemnych (0 = wszystkie)", "Número de alvos (0 = todos)", "Kara hedefi sayısı (0 = hepsi)", "Кількість наземних цілей (0 = усі)", "عدد الأهداف البرية (0 = الكل)"]),
    ("t_yaw", ["Rotate targets (°)", "Поворот целей (°)", "旋转目标 (°)", "標的の回転 (°)", "표적 회전 (°)", "Ziele drehen (°)", "Rotar objetivos (°)", "Obrót celów (°)", "Girar alvos (°)", "Hedefleri döndür (°)", "Поворот цілей (°)", "تدوير الأهداف (°)"]),
    ("t_spaa", ["Add SPAA", "Добавить ЗСУ", "添加防空车", "対空車両を追加", "대공차량 추가", "Flakpanzer hinzufügen", "Añadir antiaéreos", "Dodaj przeciwlotnicze", "Adicionar antiaéreos", "Uçaksavar ekle", "Додати ЗСУ", "إضافة مضادات جوية"]),
    ("t_extra_air", ["Add circling air targets", "Добавить воздушные цели по кругу", "添加盘旋空中目标", "旋回する空中標的を追加", "선회 공중 표적 추가", "Kreisende Luftziele hinzufügen", "Añadir blancos aéreos en círculo", "Dodaj krążące cele powietrzne", "Adicionar alvos aéreos circulando", "Daire çizen hava hedefleri ekle", "Додати повітряні цілі по колу", "إضافة أهداف جوية دائرية"]),
    ("war_mode", ["War mode: targets shoot back", "Режим войны: цели стреляют", "战争模式: 目标会还击", "戦争モード: 標的が反撃", "전쟁 모드: 표적이 반격", "Kriegsmodus: Ziele schießen zurück", "Modo guerra: los objetivos disparan", "Tryb wojny: cele strzelają", "Modo guerra: alvos atiram", "Savaş modu: hedefler ateş eder", "Режим війни: цілі стріляють", "وضع الحرب: الأهداف ترد"]),
    ("duel_enemy", ["Enemy aircraft", "Самолёт противника", "敌机型号", "敵機", "적기 기종", "Gegnerflugzeug", "Avión enemigo", "Samolot wroga", "Aeronave inimiga", "Düşman uçağı", "Літак противника", "طائرة العدو"]),
    ("duel_count", ["Number of enemies", "Число противников", "敌机数量", "敵機の数", "적기 수", "Anzahl Gegner", "Número de enemigos", "Liczba wrogów", "Número de inimigos", "Düşman sayısı", "Кількість противників", "عدد الأعداء"]),
    ("duel_skill", ["AI skill", "Навык ИИ", "AI水平", "AIの腕前", "AI 숙련도", "KI-Können", "Habilidad IA", "Umiejętności AI", "Habilidade da IA", "YZ becerisi", "Навичка ШІ", "مهارة الذكاء"]),
    ("duel_distance", ["Start distance (km)", "Дистанция старта (км)", "初始距离 (公里)", "開始距離 (km)", "시작 거리 (km)", "Startabstand (km)", "Distancia inicial (km)", "Dystans startowy (km)", "Distância inicial (km)", "Başlangıç mesafesi (km)", "Дистанція старту (км)", "مسافة البدء (كم)"]),
    ("duel_waves", ["New wave when all are down", "Новая волна после уничтожения", "全灭后刷新下一波", "全滅で次の波", "전멸 시 다음 웨이브", "Neue Welle wenn alle unten", "Nueva oleada al derribarlos", "Nowa fala po zestrzeleniu wszystkich", "Nova onda ao abater todos", "Hepsi düşünce yeni dalga", "Нова хвиля після знищення", "موجة جديدة عند إسقاط الجميع"]),
    ("skill_rookie", ["Rookie", "Новичок", "新手", "新兵", "신병", "Anfänger", "Novato", "Nowicjusz", "Novato", "Acemi", "Новачок", "مبتدئ"]),
    ("skill_normal", ["Normal", "Обычный", "普通", "普通", "보통", "Normal", "Normal", "Normalny", "Normal", "Normal", "Звичайний", "عادي"]),
    ("skill_ace", ["Ace", "Ас", "王牌", "エース", "에이스", "Ass", "As", "As", "Ás", "As", "Ас", "بارع"]),
    ("sam_note", ["The site is placed at an enemy ground position on the map. Launcher/radar linking is not confirmed in game yet.", "Позиция ставится на месте вражеской наземной техники. Связка пусковых и радара в игре ещё не подтверждена.", "阵地放置在地图上的敌方地面位置。发射车与雷达的联动尚未在游戏中验证。", "サイトはマップ上の敵地上位置に置かれます。発射機とレーダーの連動はゲーム内で未確認です。", "진지는 맵의 적 지상 위치에 배치됩니다. 발사대-레이더 연동은 아직 게임에서 확인되지 않았습니다.", "Die Stellung wird an einer feindlichen Bodenposition platziert. Die Kopplung von Werfern und Radar ist im Spiel noch nicht bestätigt.", "El sitio se coloca en una posición terrestre enemiga. El enlace lanzador/radar aún no está confirmado en el juego.", "Stanowisko stawiane jest w miejscu wrogiej jednostki naziemnej. Współpraca wyrzutni z radarem nie jest jeszcze potwierdzona w grze.", "O sítio é colocado numa posição terrestre inimiga. A ligação lançador/radar ainda não foi confirmada no jogo.", "Mevzi haritadaki bir düşman kara konumuna yerleştirilir. Rampa/radar bağlantısı oyunda henüz doğrulanmadı.", "Позиція ставиться на місці ворожої наземної техніки. Взаємодія пускових і радара в грі ще не підтверджена.", "يوضع الموقع عند موقع بري معادٍ. لم يتم التحقق بعد من ربط المنصات بالرادار داخل اللعبة."]),
    ("time", ["Time of day", "Время суток", "时间", "時間帯", "시간대", "Tageszeit", "Hora del día", "Pora dnia", "Hora do dia", "Günün saati", "Час доби", "وقت اليوم"]),
    ("weather", ["Weather", "Погода", "天气", "天候", "날씨", "Wetter", "Clima", "Pogoda", "Clima", "Hava", "Погода", "الطقس"]),
    ("exp_note", ["Options here use mission features Gaijin uses in its own missions, but are not tested in game by this app.", "Эти опции используют возможности миссий из официальных миссий Gaijin, но не проверены в игре этим приложением.", "这些选项使用Gaijin官方任务中的功能, 但本程序尚未在游戏中测试。", "Gaijin公式ミッションの機能を使いますが、本アプリではゲーム内未検証です。", "Gaijin 공식 임무의 기능을 사용하지만 이 앱에서 게임 내 검증은 되지 않았습니다.", "Diese Optionen nutzen Missionsfunktionen aus Gaijins eigenen Missionen, sind aber von dieser App nicht im Spiel getestet.", "Estas opciones usan funciones de las misiones de Gaijin, pero no están probadas en el juego por esta app.", "Te opcje korzystają z funkcji misji używanych w oficjalnych misjach Gaijina, ale ta aplikacja nie testowała ich w grze.", "Estas opções usam recursos das missões da Gaijin, mas não foram testadas no jogo por este app.", "Bu seçenekler Gaijin'in kendi görevlerindeki özellikleri kullanır ama bu uygulama tarafından oyunda test edilmedi.", "Ці опції використовують можливості з офіційних місій Gaijin, але не перевірені в грі цим застосунком.", "تستخدم هذه الخيارات ميزات من مهام Gaijin الرسمية لكنها غير مختبرة داخل اللعبة."]),
    ("exp_all_mods", ["All modifications researched", "Все модификации", "全部改装", "全改修済み", "모든 개조 적용", "Alle Modifikationen", "Todas las modificaciones", "Wszystkie modyfikacje", "Todas as modificações", "Tüm modifikasyonlar", "Усі модифікації", "كل التعديلات"]),
    ("exp_immortal", ["Indestructible player vehicle", "Неуязвимая техника игрока", "玩家载具无敌", "プレイヤー車両を無敵に", "플레이어 차량 무적", "Unzerstörbares Spielerfahrzeug", "Vehículo del jugador indestructible", "Niezniszczalny pojazd gracza", "Veículo do jogador indestrutível", "Yok edilemez oyuncu aracı", "Невразлива техніка гравця", "مركبة اللاعب لا تُدمَّر"]),
    ("exp_rearm", ["Rearm speed multiplier", "Множитель скорости перезарядки", "补给速度倍率", "補給速度倍率", "재보급 속도 배율", "Nachlade-Multiplikator", "Multiplicador de rearme", "Mnożnik szybkości uzupełniania", "Multiplicador de rearme", "Yeniden donatma çarpanı", "Множник швидкості поповнення", "مضاعف سرعة إعادة التسليح"]),
    ("exp_aced", ["Aced crew", "Экипаж-асы", "王牌乘员", "エース搭乗員", "에이스 승무원", "Ass-Besatzung", "Tripulación as", "Załoga asów", "Tripulação ás", "As mürettebat", "Екіпаж-аси", "طاقم بارع"]),
    ("exp_unl_ammo", ["Unlimited ammo", "Бесконечные боеприпасы", "无限弹药", "弾薬無制限", "무한 탄약", "Unbegrenzte Munition", "Munición ilimitada", "Nieskończona amunicja", "Munição ilimitada", "Sınırsız mühimmat", "Безкінечні боєприпаси", "ذخيرة غير محدودة"]),
    ("exp_unl_fuel", ["Unlimited fuel", "Бесконечное топливо", "无限燃料", "燃料無制限", "무한 연료", "Unbegrenzter Treibstoff", "Combustible ilimitado", "Nieskończone paliwo", "Combustível ilimitado", "Sınırsız yakıt", "Безкінечне пальне", "وقود غير محدود"]),
    ("exp_keep_type", ["Keep Gaijin's testFlight mission type", "Оставить тип миссии testFlight", "保留testFlight任务类型", "testFlightタイプを維持", "testFlight 임무 유형 유지", "Missionstyp testFlight behalten", "Mantener tipo testFlight", "Zostaw typ misji testFlight", "Manter tipo testFlight", "testFlight görev türünü koru", "Залишити тип місії testFlight", "الإبقاء على نوع testFlight"]),
    ("apply", ["Apply", "Применить", "应用", "適用", "적용", "Anwenden", "Aplicar", "Zastosuj", "Aplicar", "Uygula", "Застосувати", "تطبيق"]),
    ("undo", ["Undo last apply", "Отменить последнее", "撤销上次应用", "直前の適用を元に戻す", "마지막 적용 취소", "Letztes Anwenden rückgängig", "Deshacer último", "Cofnij ostatnie", "Desfazer último", "Son uygulamayı geri al", "Скасувати останнє", "تراجع عن آخر تطبيق"]),
    ("applied", ["Saved {0}. In game: Singleplayer > User missions.", "Сохранено {0}. В игре: Одиночные > Пользовательские миссии.", "已保存 {0}。游戏内: 单人 > 用户任务。", "{0} を保存。ゲーム内: シングル > ユーザーミッション。", "{0} 저장됨. 게임: 싱글 > 사용자 임무.", "{0} gespeichert. Im Spiel: Einzelspieler > Benutzermissionen.", "{0} guardado. En el juego: Un jugador > Misiones de usuario.", "Zapisano {0}. W grze: Jednoosobowe > Misje użytkownika.", "{0} salvo. No jogo: Um jogador > Missões do usuário.", "{0} kaydedildi. Oyunda: Tek oyunculu > Kullanıcı görevleri.", "Збережено {0}. У грі: Одиночна гра > Місії користувача.", "تم حفظ {0}. في اللعبة: لاعب واحد > مهام المستخدم."]),
    ("undone", ["Undone: {0}", "Отменено: {0}", "已撤销: {0}", "元に戻しました: {0}", "취소됨: {0}", "Rückgängig: {0}", "Deshecho: {0}", "Cofnięto: {0}", "Desfeito: {0}", "Geri alındı: {0}", "Скасовано: {0}", "تم التراجع: {0}"]),
    ("nothing_undo", ["Nothing to undo", "Нечего отменять", "没有可撤销的", "元に戻す操作なし", "취소할 항목 없음", "Nichts rückgängig zu machen", "Nada que deshacer", "Nie ma czego cofnąć", "Nada para desfazer", "Geri alınacak bir şey yok", "Нічого скасовувати", "لا شيء للتراجع"]),
    ("presets", ["Presets and sharing", "Пресеты и обмен", "预设与分享", "プリセットと共有", "프리셋과 공유", "Presets und Teilen", "Presets y compartir", "Presety i udostępnianie", "Predefinições e partilha", "Ön ayarlar ve paylaşım", "Пресети й обмін", "الإعدادات المسبقة والمشاركة"]),
    ("preset_name", ["Preset name", "Имя пресета", "预设名称", "プリセット名", "프리셋 이름", "Preset-Name", "Nombre", "Nazwa presetu", "Nome", "Ön ayar adı", "Назва пресету", "اسم الإعداد"]),
    ("save", ["Save", "Сохранить", "保存", "保存", "저장", "Speichern", "Guardar", "Zapisz", "Salvar", "Kaydet", "Зберегти", "حفظ"]),
    ("load", ["Load", "Загрузить", "加载", "読込", "불러오기", "Laden", "Cargar", "Wczytaj", "Carregar", "Yükle", "Завантажити", "تحميل"]),
    ("delete", ["Delete", "Удалить", "删除", "削除", "삭제", "Löschen", "Borrar", "Usuń", "Excluir", "Sil", "Видалити", "حذف"]),
    ("copy_code", ["Copy share code", "Копировать код", "复制分享码", "共有コードをコピー", "공유 코드 복사", "Code kopieren", "Copiar código", "Kopiuj kod", "Copiar código", "Kodu kopyala", "Копіювати код", "نسخ رمز المشاركة"]),
    ("import_code", ["Import code", "Импорт кода", "导入代码", "コードを読込", "코드 가져오기", "Code importieren", "Importar código", "Importuj kod", "Importar código", "Kodu içe aktar", "Імпорт коду", "استيراد الرمز"]),
    ("copied", ["Share code copied to clipboard", "Код скопирован", "分享码已复制", "共有コードをコピーしました", "공유 코드가 복사됨", "Code kopiert", "Código copiado", "Skopiowano kod", "Código copiado", "Kod kopyalandı", "Код скопійовано", "تم نسخ الرمز"]),
    ("settings", ["Settings", "Настройки", "设置", "設定", "설정", "Einstellungen", "Ajustes", "Ustawienia", "Configurações", "Ayarlar", "Налаштування", "الإعدادات"]),
    ("wt_folder", ["War Thunder folder", "Папка War Thunder", "War Thunder 文件夹", "War Thunder フォルダ", "War Thunder 폴더", "War-Thunder-Ordner", "Carpeta de War Thunder", "Folder War Thunder", "Pasta do War Thunder", "War Thunder klasörü", "Тека War Thunder", "مجلد War Thunder"]),
    ("detect", ["Detect", "Найти", "检测", "検出", "감지", "Erkennen", "Detectar", "Wykryj", "Detectar", "Bul", "Знайти", "اكتشاف"]),
    ("browse", ["Browse…", "Обзор…", "浏览…", "参照…", "찾아보기…", "Durchsuchen…", "Examinar…", "Przeglądaj…", "Procurar…", "Gözat…", "Огляд…", "استعراض…"]),
    ("folder_ok", ["War Thunder found", "War Thunder найден", "已找到 War Thunder", "War Thunder を検出", "War Thunder 찾음", "War Thunder gefunden", "War Thunder encontrado", "Znaleziono War Thunder", "War Thunder encontrado", "War Thunder bulundu", "War Thunder знайдено", "تم العثور على War Thunder"]),
    ("folder_bad", ["Set the War Thunder folder in Settings", "Укажите папку War Thunder в настройках", "请在设置中指定 War Thunder 文件夹", "設定で War Thunder フォルダを指定", "설정에서 War Thunder 폴더 지정", "War-Thunder-Ordner in den Einstellungen festlegen", "Indica la carpeta de War Thunder en Ajustes", "Ustaw folder War Thunder w ustawieniach", "Defina a pasta do War Thunder nas configurações", "Ayarlarda War Thunder klasörünü belirle", "Вкажіть теку War Thunder у налаштуваннях", "حدد مجلد War Thunder في الإعدادات"]),
    ("language", ["Language", "Язык", "语言", "言語", "언어", "Sprache", "Idioma", "Język", "Idioma", "Dil", "Мова", "اللغة"]),
    ("style", ["App style", "Стиль", "界面风格", "スタイル", "스타일", "Stil", "Estilo", "Styl", "Estilo", "Stil", "Стиль", "النمط"]),
    ("background", ["Background picture", "Фоновое изображение", "背景图片", "背景画像", "배경 그림", "Hintergrundbild", "Imagen de fondo", "Obraz tła", "Imagem de fundo", "Arka plan resmi", "Фонове зображення", "صورة الخلفية"]),
    ("clear", ["Clear", "Сбросить", "清除", "クリア", "지우기", "Entfernen", "Quitar", "Wyczyść", "Limpar", "Temizle", "Скинути", "مسح"]),
    ("dim", ["Dim", "Затемнение", "暗化", "暗さ", "어둡게", "Abdunkeln", "Oscurecer", "Przyciemnienie", "Escurecer", "Karart", "Затемнення", "تعتيم"]),
    ("data", ["Vehicle data", "Данные техники", "载具数据", "車両データ", "차량 데이터", "Fahrzeugdaten", "Datos de vehículos", "Dane pojazdów", "Dados de veículos", "Araç verileri", "Дані техніки", "بيانات المركبات"]),
    ("data_info", ["Game data {0}, from {1}", "Данные игры {0}, источник {1}", "游戏数据 {0}, 来源 {1}", "ゲームデータ {0}、取得元 {1}", "게임 데이터 {0}, 출처 {1}", "Spieldaten {0}, aus {1}", "Datos del juego {0}, de {1}", "Dane gry {0}, z {1}", "Dados do jogo {0}, de {1}", "Oyun verisi {0}, kaynak {1}", "Дані гри {0}, з {1}", "بيانات اللعبة {0} من {1}"]),
    ("data_ref", ["Datamine branch or tag", "Ветка или тег датамайна", "数据挖掘分支或标签", "データマインのブランチ/タグ", "데이터마인 브랜치/태그", "Datamine-Branch oder Tag", "Rama o etiqueta del datamine", "Gałąź lub tag datamine", "Ramo ou tag do datamine", "Datamine dalı veya etiketi", "Гілка або тег датамайну", "فرع أو وسم البيانات"]),
    ("update_data", ["Update vehicle data", "Обновить данные", "更新载具数据", "車両データを更新", "차량 데이터 업데이트", "Fahrzeugdaten aktualisieren", "Actualizar datos", "Aktualizuj dane pojazdów", "Atualizar dados", "Araç verilerini güncelle", "Оновити дані", "تحديث البيانات"]),
    ("reset_data", ["Use built-in data", "Встроенные данные", "使用内置数据", "内蔵データを使用", "내장 데이터 사용", "Eingebaute Daten nutzen", "Usar datos integrados", "Użyj wbudowanych danych", "Usar dados embutidos", "Yerleşik veriyi kullan", "Вбудовані дані", "استخدام البيانات المدمجة"]),
    ("working", ["Working…", "Выполняется…", "处理中…", "処理中…", "처리 중…", "Arbeite…", "Trabajando…", "Pracuję…", "Processando…", "Çalışıyor…", "Виконується…", "جارٍ العمل…"]),
    ("data_updated", ["Vehicle data updated to {0}", "Данные обновлены до {0}", "数据已更新到 {0}", "データを {0} に更新", "데이터가 {0}(으)로 업데이트됨", "Daten auf {0} aktualisiert", "Datos actualizados a {0}", "Zaktualizowano dane do {0}", "Dados atualizados para {0}", "Veriler {0} sürümüne güncellendi", "Дані оновлено до {0}", "تم تحديث البيانات إلى {0}"]),
    ("repair", ["Repair missions", "Восстановить миссии", "修复任务", "ミッションを修復", "임무 복구", "Missionen reparieren", "Reparar misiones", "Napraw misje", "Reparar missões", "Görevleri onar", "Відновити місії", "إصلاح المهام"]),
    ("repaired", ["Rewrote {0} mission file(s)", "Перезаписано файлов: {0}", "已重写 {0} 个任务文件", "{0} 件のミッションを再作成", "임무 파일 {0}개 재작성", "{0} Missionsdatei(en) neu geschrieben", "{0} misión(es) reescrita(s)", "Zapisano ponownie {0} plik(ów) misji", "{0} missão(ões) regravada(s)", "{0} görev dosyası yeniden yazıldı", "Перезаписано файлів: {0}", "أعيدت كتابة {0} ملف مهمة"]),
    ("app_update", ["App updates", "Обновления приложения", "程序更新", "アプリ更新", "앱 업데이트", "App-Updates", "Actualizaciones", "Aktualizacje aplikacji", "Atualizações", "Uygulama güncellemeleri", "Оновлення застосунку", "تحديثات التطبيق"]),
    ("check_updates", ["Check for updates", "Проверить обновления", "检查更新", "更新を確認", "업데이트 확인", "Nach Updates suchen", "Buscar actualizaciones", "Sprawdź aktualizacje", "Verificar atualizações", "Güncellemeleri denetle", "Перевірити оновлення", "التحقق من التحديثات"]),
    ("up_to_date", ["You have the latest version ({0})", "Установлена последняя версия ({0})", "已是最新版本 ({0})", "最新版です ({0})", "최신 버전입니다 ({0})", "Neueste Version ({0})", "Tienes la última versión ({0})", "Masz najnowszą wersję ({0})", "Você tem a versão mais recente ({0})", "En son sürüm ({0})", "Встановлено останню версію ({0})", "لديك أحدث إصدار ({0})"]),
    ("update_ready", ["Version {0} is available", "Доступна версия {0}", "有新版本 {0}", "バージョン {0} が利用可能", "버전 {0} 사용 가능", "Version {0} verfügbar", "Versión {0} disponible", "Dostępna wersja {0}", "Versão {0} disponível", "{0} sürümü mevcut", "Доступна версія {0}", "الإصدار {0} متاح"]),
    ("install_update", ["Install and restart", "Установить и перезапустить", "安装并重启", "インストールして再起動", "설치 후 재시작", "Installieren und neu starten", "Instalar y reiniciar", "Zainstaluj i uruchom ponownie", "Instalar e reiniciar", "Kur ve yeniden başlat", "Встановити й перезапустити", "تثبيت وإعادة التشغيل"]),
    ("uninstall", ["Uninstall", "Удалить приложение", "卸载", "アンインストール", "제거", "Deinstallieren", "Desinstalar", "Odinstaluj", "Desinstalar", "Kaldır", "Видалити застосунок", "إلغاء التثبيت"]),
    ("uninstall_q", ["Remove every mission file this app wrote, its backups and settings, then delete the app itself?", "Удалить все созданные миссии, резервные копии, настройки и само приложение?", "删除本程序写入的所有任务文件、备份和设置, 然后删除程序本身?", "このアプリが作成した全ミッション、バックアップ、設定、アプリ本体を削除しますか?", "이 앱이 만든 모든 임무 파일, 백업, 설정과 앱 자체를 삭제할까요?", "Alle von dieser App geschriebenen Missionen, Backups und Einstellungen und dann die App selbst löschen?", "¿Eliminar todas las misiones creadas, copias, ajustes y la propia app?", "Usunąć wszystkie misje zapisane przez aplikację, kopie zapasowe, ustawienia i samą aplikację?", "Remover todas as missões criadas, backups, configurações e o próprio app?", "Bu uygulamanın yazdığı tüm görevler, yedekler, ayarlar ve uygulamanın kendisi silinsin mi?", "Видалити всі створені місії, резервні копії, налаштування та сам застосунок?", "حذف كل ملفات المهام والنسخ الاحتياطية والإعدادات ثم حذف التطبيق نفسه؟"]),
    ("yes_remove", ["Yes, remove everything", "Да, удалить всё", "是, 全部删除", "はい、全て削除", "예, 모두 삭제", "Ja, alles entfernen", "Sí, eliminar todo", "Tak, usuń wszystko", "Sim, remover tudo", "Evet, hepsini sil", "Так, видалити все", "نعم، احذف الكل"]),
    ("cancel", ["Cancel", "Отмена", "取消", "キャンセル", "취소", "Abbrechen", "Cancelar", "Anuluj", "Cancelar", "İptal", "Скасувати", "إلغاء"]),
    ("close", ["Close", "Закрыть", "关闭", "閉じる", "닫기", "Schließen", "Cerrar", "Zamknij", "Fechar", "Kapat", "Закрити", "إغلاق"]),
    ("warnings", ["Notes", "Примечания", "提示", "注意", "참고", "Hinweise", "Notas", "Uwagi", "Notas", "Notlar", "Примітки", "ملاحظات"]),
    ("error", ["Error: {0}", "Ошибка: {0}", "错误: {0}", "エラー: {0}", "오류: {0}", "Fehler: {0}", "Error: {0}", "Błąd: {0}", "Erro: {0}", "Hata: {0}", "Помилка: {0}", "خطأ: {0}"]),
    ("summary", ["Summary", "Сводка", "概要", "概要", "요약", "Übersicht", "Resumen", "Podsumowanie", "Resumo", "Özet", "Підсумок", "الملخص"]),
    ("file", ["File", "Файл", "文件", "ファイル", "파일", "Datei", "Archivo", "Plik", "Arquivo", "Dosya", "Файл", "الملف"]),
    ("no_bases", ["No map in the data supports this mode", "Нет карт для этого режима", "数据中没有支持此模式的地图", "このモードに対応するマップがありません", "이 모드를 지원하는 맵이 없습니다", "Keine Karte unterstützt diesen Modus", "Ningún mapa admite este modo", "Żadna mapa w danych nie obsługuje tego trybu", "Nenhum mapa suporta este modo", "Bu modu destekleyen harita yok", "Немає мап для цього режиму", "لا توجد خريطة تدعم هذا الوضع"]),
    ("about", ["Clean-room tool. Vehicle data and base missions come from the War Thunder datamine (gszabi99). Not affiliated with Gaijin Entertainment.", "Независимая разработка. Данные техники и базовые миссии из датамайна War Thunder (gszabi99). Не связано с Gaijin Entertainment.", "独立实现。载具数据和基础任务来自 War Thunder 数据挖掘 (gszabi99)。与 Gaijin Entertainment 无关。", "独自実装。車両データと基礎ミッションは War Thunder データマイン (gszabi99) より。Gaijin Entertainment とは無関係です。", "독자 구현. 차량 데이터와 기본 임무는 War Thunder 데이터마인(gszabi99)에서 가져옵니다. Gaijin Entertainment와 무관합니다.", "Eigenständige Umsetzung. Fahrzeugdaten und Basismissionen aus dem War-Thunder-Datamine (gszabi99). Nicht mit Gaijin Entertainment verbunden.", "Implementación independiente. Datos y misiones base del datamine de War Thunder (gszabi99). Sin relación con Gaijin Entertainment.", "Niezależna implementacja. Dane pojazdów i misje bazowe z datamine War Thunder (gszabi99). Niezwiązane z Gaijin Entertainment.", "Implementação independente. Dados e missões base do datamine do War Thunder (gszabi99). Sem afiliação com a Gaijin Entertainment.", "Bağımsız uygulama. Araç verileri ve temel görevler War Thunder datamine'ından (gszabi99). Gaijin Entertainment ile bağlantısı yoktur.", "Незалежна реалізація. Дані техніки та базові місії з датамайну War Thunder (gszabi99). Не пов'язано з Gaijin Entertainment.", "تنفيذ مستقل. بيانات المركبات والمهام الأساسية من بيانات War Thunder (gszabi99). لا علاقة له بـ Gaijin Entertainment."]),
    ("client_live", ["Live", "Основной", "正式服", "本番", "라이브", "Live", "Live", "Live", "Live", "Canlı", "Основний", "الرئيسي"]),
    ("client_dev", ["Dev server", "Dev-сервер", "开发服", "開発サーバー", "개발 서버", "Dev-Server", "Servidor dev", "Serwer dev", "Servidor dev", "Dev sunucusu", "Dev-сервер", "خادم التطوير"]),
    ("wt_folder_dev", ["War Thunder Dev Server folder", "Папка клиента Dev-сервера", "开发服客户端文件夹", "開発サーバー版フォルダ", "개발 서버 클라이언트 폴더", "Ordner des Dev-Server-Clients", "Carpeta del cliente dev", "Folder klienta serwera dev", "Pasta do cliente dev", "Dev sunucusu istemci klasörü", "Тека клієнта Dev-сервера", "مجلد عميل خادم التطوير"]),
    ("folder_bad_dev", ["Set the Dev Server client folder in Settings", "Укажите папку клиента Dev-сервера в настройках", "请在设置中指定开发服客户端文件夹", "設定で開発サーバー版フォルダを指定", "설정에서 개발 서버 클라이언트 폴더 지정", "Ordner des Dev-Server-Clients in den Einstellungen festlegen", "Indica la carpeta del cliente dev en Ajustes", "Ustaw folder klienta serwera dev w ustawieniach", "Defina a pasta do cliente dev nas configurações", "Ayarlarda Dev sunucusu klasörünü belirle", "Вкажіть теку клієнта Dev-сервера в налаштуваннях", "حدد مجلد عميل خادم التطوير في الإعدادات"]),
    ("dev_closed", ["No Dev Server build in the datamine right now", "Сейчас в датамайне нет сборки Dev-сервера", "数据挖掘中暂无开发服版本", "現在データマインに開発サーバー版はありません", "현재 데이터마인에 개발 서버 빌드가 없습니다", "Derzeit kein Dev-Server-Build im Datamine", "Ahora no hay versión dev en el datamine", "W datamine nie ma teraz buildu serwera dev", "Não há build dev no datamine agora", "Datamine'da şu an Dev sunucusu sürümü yok", "Зараз у датамайні немає збірки Dev-сервера", "لا يوجد إصدار لخادم التطوير حالياً"]),
    ("newest", ["Newest in datamine: live {0}, dev {1}", "Новейшие в датамайне: основной {0}, dev {1}", "数据挖掘最新: 正式 {0}, 开发 {1}", "データマイン最新: 本番 {0}、開発 {1}", "데이터마인 최신: 라이브 {0}, 개발 {1}", "Neueste im Datamine: Live {0}, Dev {1}", "Lo más nuevo: live {0}, dev {1}", "Najnowsze w datamine: live {0}, dev {1}", "Mais recentes: live {0}, dev {1}", "Datamine'daki en yeni: canlı {0}, dev {1}", "Найновіші в датамайні: основний {0}, dev {1}", "الأحدث: الرئيسي {0}، التطوير {1}"]),
    ("force_tag", ["Use this tag (empty = newest)", "Тег (пусто = новейший)", "指定标签 (留空=最新)", "タグ指定 (空欄=最新)", "태그 지정 (비우면 최신)", "Tag erzwingen (leer = neuester)", "Etiqueta (vacío = más nueva)", "Tag (puste = najnowszy)", "Tag (vazio = mais recente)", "Etiket (boş = en yeni)", "Тег (порожньо = найновіший)", "الوسم (فارغ = الأحدث)"]),
    ("vehicles_count", ["{0} vehicles", "Техники: {0}", "{0} 个载具", "{0} 両", "차량 {0}대", "{0} Fahrzeuge", "{0} vehículos", "Pojazdów: {0}", "{0} veículos", "{0} araç", "Техніки: {0}", "{0} مركبة"]),
    ("dev_note", ["Dev Server vehicles exist only in the Dev Server client; missions are written to its folder.", "Техника Dev-сервера есть только в его клиенте; миссии пишутся в его папку.", "开发服载具仅存在于开发服客户端, 任务写入其文件夹。", "開発サーバーの車両は開発サーバー版にのみ存在し、ミッションはそのフォルダに保存されます。", "개발 서버 차량은 개발 서버 클라이언트에만 있으며 임무는 해당 폴더에 저장됩니다.", "Dev-Server-Fahrzeuge gibt es nur im Dev-Server-Client; Missionen werden in dessen Ordner geschrieben.", "Los vehículos dev solo existen en el cliente dev; las misiones se guardan en su carpeta.", "Pojazdy z serwera dev istnieją tylko w kliencie dev; misje zapisują się w jego folderze.", "Veículos dev só existem no cliente dev; as missões vão para a pasta dele.", "Dev sunucusu araçları yalnızca Dev istemcisinde var; görevler onun klasörüne yazılır.", "Техніка Dev-сервера є лише в його клієнті; місії пишуться в його теку.", "مركبات خادم التطوير موجودة في عميله فقط وتُحفظ المهام في مجلده."]),
    ("share", ["Share", "Поделиться", "分享", "共有", "공유", "Teilen", "Compartir", "Udostępnij", "Compartilhar", "Paylaş", "Поділитися", "مشاركة"]),
    ("ai_unit", ["AI unit", "ИИ-юнит", "AI单位", "AIユニット", "AI 유닛", "KI-Einheit", "Unidad IA", "Jednostka AI", "Unidade IA", "YZ birimi", "ШІ-юніт", "وحدة آلية"]),
    ("not_in_tree", ["Not in research tree", "Нет в дереве", "不在科技树", "ツリー外", "트리에 없음", "Nicht im Forschungsbaum", "Fuera del árbol", "Poza drzewkiem", "Fora da árvore", "Ağaçta yok", "Поза деревом", "خارج شجرة البحث"]),
    ("presets_btn", ["Presets", "Пресеты", "预设", "プリセット", "프리셋", "Presets", "Presets", "Presety", "Predefinições", "Ön ayarlar", "Пресети", "الإعدادات"]),
];

fn index() -> &'static HashMap<&'static str, &'static [&'static str; 12]> {
    static IDX: OnceLock<HashMap<&'static str, &'static [&'static str; 12]>> = OnceLock::new();
    IDX.get_or_init(|| TABLE.iter().map(|(k, v)| (*k, v)).collect())
}

/// Translate `key` into language `lang` (index into `LANGS`); falls back to English, then the key.
pub fn tr(lang: usize, key: &'static str) -> &'static str {
    match index().get(key) {
        Some(row) => {
            let s = row[lang.min(11)];
            if s.is_empty() {
                row[0]
            } else {
                s
            }
        }
        None => key,
    }
}

/// Translate and substitute `{0}`, `{1}`.
pub fn trf(lang: usize, key: &'static str, args: &[&str]) -> String {
    let mut s = tr(lang, key).to_string();
    for (i, a) in args.iter().enumerate() {
        s = s.replace(&format!("{{{i}}}"), a);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_complete_and_unique() {
        let mut seen = std::collections::HashSet::new();
        for (k, row) in TABLE {
            assert!(seen.insert(*k), "duplicate key {k}");
            for (i, s) in row.iter().enumerate() {
                assert!(!s.is_empty(), "{k} missing in {}", LANGS[i].0);
                let en_args = row[0].matches("{0}").count() + row[0].matches("{1}").count();
                let args = s.matches("{0}").count() + s.matches("{1}").count();
                assert_eq!(en_args, args, "{k} placeholder mismatch in {}", LANGS[i].0);
            }
        }
        assert_eq!(trf(7, "ammo_slot", &["2"]), "Pocisk 2");
    }
}
