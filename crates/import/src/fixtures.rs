//! `.fig` and IDML documents built in code, for tests and the Phase 6 sample deck. No file made by
//! Figma or InDesign is in this repository (AGENTS.md §1.1): these are written from the public
//! descriptions of the formats with `craft-fig`'s and `craft-idml`'s writers. Their content (the
//! words, colours and the 4 × 4 checker picture) is contributor-original.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use craft_fig::kiwi::{Kv, Schema, encode};

/// A 4 × 4 checker PNG (orange and blue), made for these fixtures.
pub const CHECKER_PNG: &[u8] = &[
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00, 0x04,
    0x08, 0x02, 0x00, 0x00, 0x00, 0x26, 0x93, 0x09, 0x29, 0x00, 0x00, 0x00, 0x18, 0x49, 0x44, 0x41, 0x54, 0x78, 0xda, 0x63, 0x78, 0xe0, 0x60, 0xa0,
    0x90, 0x70, 0x00, 0x42, 0x32, 0xc0, 0x59, 0x40, 0x92, 0x01, 0xa7, 0x0c, 0x00, 0x15, 0xd2, 0x14, 0x81, 0xdc, 0x62, 0x60, 0x08, 0x00, 0x00, 0x00,
    0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

/// The hash `CHECKER_PNG` is stored under in a `.fig` (any hex name works for the container).
pub const CHECKER_HASH: &str = "c4ec6e7c4ec6e7c4ec6e7c4ec6e7c4ec6e7c4ec6";

/// The subset of the `.fig` schema these fixtures use, in kiwi's compact text form. Every file
/// carries its own schema, so a reader goes by these names.
const FIG_SCHEMA: &str = "
enum NodeType NONE DOCUMENT CANVAS GROUP FRAME BOOLEAN_OPERATION VECTOR STAR LINE ELLIPSE RECTANGLE REGULAR_POLYGON ROUNDED_RECTANGLE TEXT SLICE SYMBOL INSTANCE
enum PaintType SOLID GRADIENT_LINEAR IMAGE
enum ImageScaleMode STRETCH FIT FILL TILE
enum TextAlignHorizontal LEFT CENTER RIGHT JUSTIFIED
struct GUID uint sessionID, uint localID
struct Color float r, float g, float b, float a
struct Vector float x, float y
struct Matrix float m00, float m01, float m02, float m10, float m11, float m12
struct ColorStop Color color, float position
message Image byte[] hash, string name
message Paint PaintType type, Color color, float opacity, bool visible, Image image, ColorStop[] stops, ImageScaleMode imageScaleMode
message ParentIndex GUID guid, string position
message FontName string family, string style, string postscript
message TextData string characters
message NodeChange GUID guid, ParentIndex parentIndex, NodeType type, string name, bool visible, float opacity, Vector size, Matrix transform, Paint[] fillPaints, Paint[] strokePaints, float strokeWeight, float cornerRadius, float fontSize, FontName fontName, TextData textData, TextAlignHorizontal textAlignHorizontal
message Message NodeChange[] nodeChanges
";

/// A layer of a `.fig` fixture.
#[derive(Clone, Debug)]
pub struct FigLayer {
    pub kind: &'static str,
    pub name: String,
    /// Position in the parent (x, y), size (w, h), rotation in degrees.
    pub at: (f32, f32),
    pub size: (f32, f32),
    pub rotation: f32,
    pub fill: Option<[f32; 4]>,
    pub stroke: Option<([f32; 4], f32)>,
    pub radius: f32,
    pub image: bool,
    pub gradient: Option<([f32; 4], [f32; 4])>,
    pub text: Option<(String, f32, &'static str)>,
    pub visible: bool,
    pub children: Vec<FigLayer>,
}

impl FigLayer {
    pub fn new(kind: &'static str, name: &str, at: (f32, f32), size: (f32, f32)) -> Self {
        FigLayer {
            kind,
            name: name.into(),
            at,
            size,
            rotation: 0.0,
            fill: None,
            stroke: None,
            radius: 0.0,
            image: false,
            gradient: None,
            text: None,
            visible: true,
            children: vec![],
        }
    }
    pub fn fill(mut self, c: [f32; 4]) -> Self {
        self.fill = Some(c);
        self
    }
    pub fn stroke(mut self, c: [f32; 4], w: f32) -> Self {
        self.stroke = Some((c, w));
        self
    }
    pub fn radius(mut self, r: f32) -> Self {
        self.radius = r;
        self
    }
    pub fn rotate(mut self, deg: f32) -> Self {
        self.rotation = deg;
        self
    }
    pub fn image(mut self) -> Self {
        self.image = true;
        self
    }
    pub fn gradient(mut self, a: [f32; 4], b: [f32; 4]) -> Self {
        self.gradient = Some((a, b));
        self
    }
    pub fn text(mut self, t: &str, size: f32, align: &'static str) -> Self {
        self.text = Some((t.into(), size, align));
        self
    }
    pub fn hidden(mut self) -> Self {
        self.visible = false;
        self
    }
    pub fn with(mut self, children: Vec<FigLayer>) -> Self {
        self.children = children;
        self
    }
}

fn guid(n: u32) -> Kv<'static> {
    Kv::Object(vec![("sessionID", Kv::Uint(1)), ("localID", Kv::Uint(u64::from(n)))])
}

fn color(c: [f32; 4]) -> Kv<'static> {
    Kv::Object(vec![("r", Kv::Float(c[0])), ("g", Kv::Float(c[1])), ("b", Kv::Float(c[2])), ("a", Kv::Float(c[3]))])
}

fn solid(c: [f32; 4]) -> Kv<'static> {
    Kv::Object(vec![("type", Kv::Enum("SOLID")), ("color", color(c)), ("opacity", Kv::Float(1.0)), ("visible", Kv::Bool(true))])
}

fn hex(s: &str) -> Vec<u8> {
    (0..s.len() / 2).map(|i| u8::from_str_radix(&s[2 * i..2 * i + 2], 16).unwrap()).collect()
}

fn node(out: &mut Vec<Kv<'static>>, next: &mut u32, parent: u32, index: usize, l: &FigLayer) {
    let id = *next;
    *next += 1;
    let (s, c) = (l.rotation.to_radians().sin(), l.rotation.to_radians().cos());
    let mut f: Vec<(&'static str, Kv<'static>)> = vec![
        ("guid", guid(id)),
        ("parentIndex", Kv::Object(vec![("guid", guid(parent)), ("position", Kv::Str(format!("{}", (b'a' + (index % 26) as u8) as char)))])),
        ("type", Kv::Enum(l.kind)),
        ("name", Kv::Str(l.name.clone())),
        ("visible", Kv::Bool(l.visible)),
        ("opacity", Kv::Float(1.0)),
        ("size", Kv::Object(vec![("x", Kv::Float(l.size.0)), ("y", Kv::Float(l.size.1))])),
        (
            "transform",
            Kv::Object(vec![
                ("m00", Kv::Float(c)),
                ("m01", Kv::Float(-s)),
                ("m02", Kv::Float(l.at.0)),
                ("m10", Kv::Float(s)),
                ("m11", Kv::Float(c)),
                ("m12", Kv::Float(l.at.1)),
            ]),
        ),
    ];
    let mut fills = Vec::new();
    if let Some(c) = l.fill {
        fills.push(solid(c));
    }
    if let Some((a, b)) = l.gradient {
        fills.push(Kv::Object(vec![
            ("type", Kv::Enum("GRADIENT_LINEAR")),
            ("opacity", Kv::Float(1.0)),
            ("visible", Kv::Bool(true)),
            (
                "stops",
                Kv::Array(vec![
                    Kv::Object(vec![("color", color(a)), ("position", Kv::Float(0.0))]),
                    Kv::Object(vec![("color", color(b)), ("position", Kv::Float(1.0))]),
                ]),
            ),
        ]));
    }
    if l.image {
        fills.push(Kv::Object(vec![
            ("type", Kv::Enum("IMAGE")),
            ("opacity", Kv::Float(1.0)),
            ("visible", Kv::Bool(true)),
            ("image", Kv::Object(vec![("hash", Kv::Bytes(hex(CHECKER_HASH))), ("name", Kv::Str("checker".into()))])),
            ("imageScaleMode", Kv::Enum("FILL")),
        ]));
    }
    if !fills.is_empty() {
        f.push(("fillPaints", Kv::Array(fills)));
    }
    if let Some((c, w)) = l.stroke {
        f.push(("strokePaints", Kv::Array(vec![solid(c)])));
        f.push(("strokeWeight", Kv::Float(w)));
    }
    if l.radius > 0.0 {
        f.push(("cornerRadius", Kv::Float(l.radius)));
    }
    if let Some((t, size, align)) = &l.text {
        f.push(("fontSize", Kv::Float(*size)));
        f.push((
            "fontName",
            Kv::Object(vec![("family", Kv::Str("Inter".into())), ("style", Kv::Str("Bold".into())), ("postscript", Kv::Str(String::new()))]),
        ));
        f.push(("textData", Kv::Object(vec![("characters", Kv::Str(t.clone()))])));
        f.push(("textAlignHorizontal", Kv::Enum(align)));
    }
    out.push(Kv::Object(f));
    for (i, c) in l.children.iter().enumerate() {
        node(out, next, id, i, c);
    }
}

/// A `.fig` file named `name` whose one page holds `layers` (frames become slides).
pub fn fig(name: &str, layers: &[FigLayer]) -> Vec<u8> {
    let schema = Schema::parse(FIG_SCHEMA).unwrap();
    let mut changes = vec![
        Kv::Object(vec![("guid", guid(0)), ("type", Kv::Enum("DOCUMENT")), ("name", Kv::Str("Document".into()))]),
        Kv::Object(vec![
            ("guid", guid(1)),
            ("parentIndex", Kv::Object(vec![("guid", guid(0)), ("position", Kv::Str("a".into()))])),
            ("type", Kv::Enum("CANVAS")),
            ("name", Kv::Str("Page 1".into())),
        ]),
    ];
    let mut next = 2;
    for (i, l) in layers.iter().enumerate() {
        node(&mut changes, &mut next, 1, i, l);
    }
    let msg = Kv::Object(vec![("nodeChanges", Kv::Array(changes))]);
    let root = schema.find("Message").unwrap();
    let canvas = craft_fig::encode_canvas(&encode::schema(&schema), &encode::message(&schema, root, &msg).unwrap()).unwrap();
    craft_fig::write_archive(&craft_fig::Package {
        file_name: name,
        background: [0.9, 0.9, 0.9, 1.0],
        canvas: &canvas,
        images: &[(CHECKER_HASH, CHECKER_PNG)],
        thumbnail: None,
    })
    .unwrap()
}

const INK: [f32; 4] = [0.07, 0.11, 0.2, 1.0];
const TEAL: [f32; 4] = [0.1, 0.55, 0.6, 1.0];
const CORAL: [f32; 4] = [0.95, 0.42, 0.33, 1.0];
const PAPER: [f32; 4] = [0.98, 0.97, 0.94, 1.0];

/// Two 1920 × 1080 frames: a title card and a card grid with an image fill, a rotated badge, a
/// gradient and a hidden layer.
pub fn sample_fig() -> Vec<u8> {
    let title = FigLayer::new("FRAME", "Title card", (0.0, 0.0), (1920.0, 1080.0)).fill(PAPER).with(vec![
        FigLayer::new("RECTANGLE", "Band", (0.0, 760.0), (1920.0, 320.0)).fill(TEAL),
        FigLayer::new("TEXT", "Title", (160.0, 260.0), (1600.0, 180.0)).fill(INK).text("Imported from a .fig file", 120.0, "LEFT"),
        FigLayer::new("TEXT", "Subtitle", (160.0, 460.0), (1600.0, 80.0)).fill(INK).text("Frames become slides", 56.0, "LEFT"),
        FigLayer::new("ELLIPSE", "Dot", (1640.0, 120.0), (160.0, 160.0)).fill(CORAL),
    ]);
    let card = |x: f32, name: &str, text: &str| {
        FigLayer::new("FRAME", name, (x, 300.0), (480.0, 560.0)).fill([1.0, 1.0, 1.0, 1.0]).stroke(TEAL, 4.0).radius(32.0).with(vec![
            FigLayer::new("RECTANGLE", "Picture", (40.0, 40.0), (400.0, 260.0)).image().radius(16.0),
            FigLayer::new("TEXT", "Label", (40.0, 340.0), (400.0, 160.0)).fill(INK).text(text, 44.0, "CENTER"),
        ])
    };
    let grid = FigLayer::new("FRAME", "Cards", (0.0, 1200.0), (1920.0, 1080.0)).fill(PAPER).with(vec![
        FigLayer::new("TEXT", "Heading", (160.0, 120.0), (1600.0, 120.0)).fill(INK).text("Three cards\nin a frame", 64.0, "LEFT"),
        card(160.0, "Card A", "Pictures"),
        card(720.0, "Card B", "Corners"),
        card(1280.0, "Card C", "Strokes"),
        FigLayer::new("STAR", "Badge", (1680.0, 140.0), (140.0, 140.0)).fill(CORAL).rotate(20.0),
        FigLayer::new("RECTANGLE", "Fade", (160.0, 920.0), (1600.0, 40.0)).gradient(TEAL, CORAL),
        FigLayer::new("RECTANGLE", "Hidden note", (0.0, 0.0), (100.0, 100.0)).fill(CORAL).hidden(),
    ]);
    fig("Phase 6 fixture", &[title, grid])
}

const IDPKG: &str = "http://ns.adobe.com/AdobeInDesign/idml/1.0/packaging";

/// A path for `PathGeometry`: the corners of `(x, y, w, h)`, or the given points with handles.
fn rect_path(x: f64, y: f64, w: f64, h: f64) -> String {
    let p = |a: f64, b: f64| format!(r#"<PathPointType Anchor="{a} {b}" LeftDirection="{a} {b}" RightDirection="{a} {b}"/>"#);
    format!(
        r#"<Properties><PathGeometry><GeometryPathType PathOpen="false"><PathPointArray>{}{}{}{}</PathPointArray></GeometryPathType></PathGeometry></Properties>"#,
        p(x, y),
        p(x, y + h),
        p(x + w, y + h),
        p(x + w, y)
    )
}

/// An IDML package of two 612 × 792 pages (US Letter): a title page with a coloured band, a
/// threaded headline and a curved polygon; a second page with an embedded picture, an oval, a
/// line and two paragraphs of body text.
pub fn sample_idml() -> Vec<u8> {
    let designmap = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Document xmlns:idPkg="{IDPKG}" DOMVersion="18.0" Self="d" Name="Phase 6 fixture">
<idPkg:Graphic src="Resources/Graphic.xml"/>
<idPkg:Spread src="Spreads/Spread_u1.xml"/>
<idPkg:Spread src="Spreads/Spread_u2.xml"/>
<idPkg:Story src="Stories/Story_s1.xml"/>
<idPkg:Story src="Stories/Story_s2.xml"/>
</Document>"#
    );
    let graphic = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Graphic xmlns:idPkg="{IDPKG}" DOMVersion="18.0">
<Color Self="Color/Teal" Model="Process" Space="RGB" ColorValue="26 140 153" Name="Teal"/>
<Color Self="Color/Coral" Model="Process" Space="CMYK" ColorValue="0 60 70 0" Name="Coral"/>
<Color Self="Color/Ink" Model="Process" Space="RGB" ColorValue="18 28 51" Name="Ink"/>
</idPkg:Graphic>"#
    );
    // Each page's inner coordinates: 0, 0 at its top left (ItemTransform moves it in the spread).
    let spread1 = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Spread xmlns:idPkg="{IDPKG}" DOMVersion="18.0">
<Spread Self="u1" PageCount="1" ItemTransform="1 0 0 1 0 0">
<Page Self="p1" Name="1" GeometricBounds="0 0 792 612" ItemTransform="1 0 0 1 0 -396"/>
<Rectangle Self="r1" Name="Band" FillColor="Color/Teal" StrokeColor="Swatch/None" ItemTransform="1 0 0 1 0 0">{band}</Rectangle>
<TextFrame Self="t1" Name="Headline" ParentStory="s1" FillColor="Swatch/None" ItemTransform="1 0 0 1 0 0">{head}</TextFrame>
<Polygon Self="g1" Name="Wave" FillColor="Color/Coral" FillTint="80" StrokeColor="Color/Ink" StrokeWeight="2" ItemTransform="1 0 0 1 0 0"><Properties><PathGeometry><GeometryPathType PathOpen="false"><PathPointArray>
<PathPointType Anchor="72 -36" LeftDirection="72 -36" RightDirection="180 -120"/>
<PathPointType Anchor="306 -36" LeftDirection="200 40" RightDirection="420 -120"/>
<PathPointType Anchor="540 -36" LeftDirection="440 40" RightDirection="540 -36"/>
<PathPointType Anchor="540 60" LeftDirection="540 60" RightDirection="540 60"/>
<PathPointType Anchor="72 60" LeftDirection="72 60" RightDirection="72 60"/>
</PathPointArray></GeometryPathType></PathGeometry></Properties></Polygon>
<Rectangle Self="r9" Name="Pasteboard note" FillColor="Color/Coral" ItemTransform="1 0 0 1 0 0">{paste}</Rectangle>
</Spread>
</idPkg:Spread>"#,
        band = rect_path(0.0, -396.0, 612.0, 260.0),
        head = rect_path(54.0, -126.0, 504.0, 54.0),
        paste = rect_path(700.0, -300.0, 100.0, 100.0),
    );
    let png = craft_idml::value::base64_encode(CHECKER_PNG);
    let spread2 = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Spread xmlns:idPkg="{IDPKG}" DOMVersion="18.0">
<Spread Self="u2" PageCount="1" ItemTransform="1 0 0 1 0 0">
<Page Self="p2" Name="2" GeometricBounds="0 0 792 612" ItemTransform="1 0 0 1 0 -396"/>
<Rectangle Self="r2" Name="Photo" StrokeColor="Color/Ink" StrokeWeight="1" ItemTransform="1 0 0 1 0 0">{photo}<Image Self="i1" ItemTransform="1 0 0 1 54 -342"><Properties><Contents>{png}</Contents></Properties></Image></Rectangle>
<Oval Self="o1" Name="Sun" FillColor="Color/Coral" ItemTransform="1 0 0 1 0 0">{sun}</Oval>
<GraphicLine Self="l1" Name="Rule" StrokeColor="Color/Teal" StrokeWeight="4" ItemTransform="1 0 0 1 0 0"><Properties><PathGeometry><GeometryPathType PathOpen="true"><PathPointArray>
<PathPointType Anchor="54 0" LeftDirection="54 0" RightDirection="54 0"/>
<PathPointType Anchor="558 0" LeftDirection="558 0" RightDirection="558 0"/>
</PathPointArray></GeometryPathType></PathGeometry></Properties></GraphicLine>
<TextFrame Self="t2" Name="Body" ParentStory="s2" ItemTransform="1 0 0 1 0 0">{body}</TextFrame>
</Spread>
</idPkg:Spread>"#,
        photo = rect_path(54.0, -342.0, 300.0, 300.0),
        sun = rect_path(400.0, -320.0, 150.0, 150.0),
        body = rect_path(54.0, 30.0, 504.0, 300.0),
    );
    let story = |id: &str, body: &str| {
        format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Story xmlns:idPkg="{IDPKG}" DOMVersion="18.0"><Story Self="{id}">{body}</Story></idPkg:Story>"#
        )
    };
    let s1 = story(
        "s1",
        r#"<ParagraphStyleRange Justification="CenterAlign"><CharacterStyleRange PointSize="36" FontStyle="Bold" FillColor="Color/Ink"><Content>Pages become slides</Content></CharacterStyleRange></ParagraphStyleRange>"#,
    );
    let s2 = story(
        "s2",
        r#"<ParagraphStyleRange><CharacterStyleRange PointSize="14" FillColor="Color/Ink"><Content>Text frames keep their story: font size, colour and alignment.</Content><Br/></CharacterStyleRange></ParagraphStyleRange><ParagraphStyleRange Justification="RightAlign"><CharacterStyleRange PointSize="14" FontStyle="Italic" FillColor="Color/Teal"><Content>A second paragraph, in italic.</Content></CharacterStyleRange></ParagraphStyleRange>"#,
    );
    craft_idml::write_package(&[
        ("designmap.xml", designmap.as_bytes()),
        ("Resources/Graphic.xml", graphic.as_bytes()),
        ("Spreads/Spread_u1.xml", spread1.as_bytes()),
        ("Spreads/Spread_u2.xml", spread2.as_bytes()),
        ("Stories/Story_s1.xml", s1.as_bytes()),
        ("Stories/Story_s2.xml", s2.as_bytes()),
    ])
    .unwrap()
}

/// An IDML package of one 960 × 540 pt page (16:9): a band, a headline, an embedded picture in a
/// stroked frame, an oval, a rule and a story of two paragraphs.
pub fn wide_idml() -> Vec<u8> {
    idml_pages(1)
}

/// An IDML package of `n` pages like [`wide_idml`]'s, one spread and two stories each.
pub fn idml_pages(n: usize) -> Vec<u8> {
    let includes: String = (0..n)
        .map(|k| format!("<idPkg:Spread src=\"Spreads/Spread_w{k}.xml\"/>\n<idPkg:Story src=\"Stories/Story_w{k}a.xml\"/>\n<idPkg:Story src=\"Stories/Story_w{k}b.xml\"/>\n"))
        .collect();
    let designmap = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Document xmlns:idPkg="{IDPKG}" DOMVersion="18.0" Self="d" Name="Wide fixture">
<idPkg:Graphic src="Resources/Graphic.xml"/>
{includes}</Document>"#
    );
    let graphic = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Graphic xmlns:idPkg="{IDPKG}" DOMVersion="18.0">
<Color Self="Color/Teal" Model="Process" Space="RGB" ColorValue="26 140 153" Name="Teal"/>
<Color Self="Color/Coral" Model="Process" Space="CMYK" ColorValue="0 60 70 0" Name="Coral"/>
<Color Self="Color/Ink" Model="Process" Space="RGB" ColorValue="18 28 51" Name="Ink"/>
</idPkg:Graphic>"#
    );
    let png = craft_idml::value::base64_encode(CHECKER_PNG);
    let mut parts: Vec<(String, Vec<u8>)> =
        vec![("designmap.xml".into(), designmap.into_bytes()), ("Resources/Graphic.xml".into(), graphic.into_bytes())];
    for k in 0..n {
        let spread = format!(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Spread xmlns:idPkg="{IDPKG}" DOMVersion="18.0">
<Spread Self="w{k}" PageCount="1" ItemTransform="1 0 0 1 0 0">
<Page Self="wp{k}" Name="{page}" GeometricBounds="0 0 540 960" ItemTransform="1 0 0 1 0 -270"/>
<Rectangle Self="wr{k}" Name="Band" FillColor="Color/Teal" FillTint="20" StrokeColor="Swatch/None" ItemTransform="1 0 0 1 0 0">{band}</Rectangle>
<TextFrame Self="wt{k}" Name="Headline" ParentStory="w{k}a" ItemTransform="1 0 0 1 0 0">{head}</TextFrame>
<Rectangle Self="wq{k}" Name="Photo" StrokeColor="Color/Ink" StrokeWeight="2" ItemTransform="1 0 0 1 0 0">{photo}<Image Self="wi{k}" ItemTransform="1 0 0 1 60 -110"><Properties><Contents>{png}</Contents></Properties></Image></Rectangle>
<Oval Self="wo{k}" Name="Sun" FillColor="Color/Coral" ItemTransform="1 0 0 1 0 0">{sun}</Oval>
<GraphicLine Self="wl{k}" Name="Rule" StrokeColor="Color/Teal" StrokeWeight="4" ItemTransform="1 0 0 1 0 0"><Properties><PathGeometry><GeometryPathType PathOpen="true"><PathPointArray>
<PathPointType Anchor="400 -60" LeftDirection="400 -60" RightDirection="400 -60"/>
<PathPointType Anchor="900 -60" LeftDirection="900 -60" RightDirection="900 -60"/>
</PathPointArray></GeometryPathType></PathGeometry></Properties></GraphicLine>
<TextFrame Self="wu{k}" Name="Body" ParentStory="w{k}b" ItemTransform="1 0 0 1 0 0">{body}</TextFrame>
</Spread>
</idPkg:Spread>"#,
            page = k + 1,
            band = rect_path(0.0, -270.0, 960.0, 130.0),
            head = rect_path(60.0, -232.0, 840.0, 60.0),
            photo = rect_path(60.0, -110.0, 280.0, 280.0),
            sun = rect_path(780.0, 40.0, 120.0, 120.0),
            body = rect_path(400.0, -36.0, 360.0, 200.0),
        );
        let story = |id: &str, body: &str| {
            format!(
                r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<idPkg:Story xmlns:idPkg="{IDPKG}" DOMVersion="18.0"><Story Self="{id}">{body}</Story></idPkg:Story>"#
            )
        };
        let s1 = story(
            &format!("w{k}a"),
            r#"<ParagraphStyleRange><CharacterStyleRange PointSize="40" FontStyle="Bold" FillColor="Color/Ink"><Content>A page from an IDML package</Content></CharacterStyleRange></ParagraphStyleRange>"#,
        );
        let s2 = story(
            &format!("w{k}b"),
            r#"<ParagraphStyleRange><CharacterStyleRange PointSize="20" FillColor="Color/Ink"><Content>Frames, pictures and stories keep their place on the page.</Content><Br/></CharacterStyleRange></ParagraphStyleRange><ParagraphStyleRange><CharacterStyleRange PointSize="20" FontStyle="Italic" FillColor="Color/Teal"><Content>Colours come from its swatches.</Content></CharacterStyleRange></ParagraphStyleRange>"#,
        );
        parts.push((format!("Spreads/Spread_w{k}.xml"), spread.into_bytes()));
        parts.push((format!("Stories/Story_w{k}a.xml"), s1.into_bytes()));
        parts.push((format!("Stories/Story_w{k}b.xml"), s2.into_bytes()));
    }
    craft_idml::write_package(&parts).unwrap()
}

/// A `.fig` file of `n` frames like [`sample_fig`]'s card grid.
pub fn fig_frames(n: usize) -> Vec<u8> {
    let card = |x: f32, name: &str, text: &str| {
        FigLayer::new("FRAME", name, (x, 300.0), (480.0, 560.0)).fill([1.0, 1.0, 1.0, 1.0]).stroke(TEAL, 4.0).radius(32.0).with(vec![
            FigLayer::new("RECTANGLE", "Picture", (40.0, 40.0), (400.0, 260.0)).image().radius(16.0),
            FigLayer::new("TEXT", "Label", (40.0, 340.0), (400.0, 160.0)).fill(INK).text(text, 44.0, "CENTER"),
        ])
    };
    let frames: Vec<FigLayer> = (0..n)
        .map(|i| {
            FigLayer::new("FRAME", &format!("Frame {}", i + 1), (0.0, 1200.0 * i as f32), (1920.0, 1080.0)).fill(PAPER).with(vec![
                FigLayer::new("TEXT", "Heading", (160.0, 120.0), (1600.0, 120.0)).fill(INK).text("Three cards\nin a frame", 64.0, "LEFT"),
                card(160.0, "Card A", "Pictures"),
                card(720.0, "Card B", "Corners"),
                card(1280.0, "Card C", "Strokes"),
                FigLayer::new("STAR", "Badge", (1680.0, 140.0), (140.0, 140.0)).fill(CORAL).rotate(20.0),
            ])
        })
        .collect();
    fig("Many frames", &frames)
}
