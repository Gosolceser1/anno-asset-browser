//! All that the user can ask the window for, whether with a button, a menu or a key.
use anno_crowd::opening::spread::Direction;

use crate::choice::Part;
use crate::pace::VSync;
use crate::slice_tool::With;
use crate::wishes::Sees;

use super::arrange;
use super::building;
use super::chain;
use super::extract::Act;
use super::graphics;
use super::lighting;
use super::outside;
use super::plot;
use super::scenes;
use super::texts::What;
use super::tree;
use crate::journal::Log;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Assets,
    Extract,
    Tools,
    /// What the jobs wrote; no button leads there, but "Details" and the menu Logs.
    Output,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Does {
    /// The menu behind the three lines.
    Menu,
    Open(Page),
    Games,
    /// That one of the games that were found.
    Game(usize),
    /// The names in that one of the game's languages; None: in the one that the game has.
    Language(Option<usize>),
    /// Several objects side by side.
    Scene(scenes::Act),
    Arrange(arrange::Act),
    /// Lay the modules of a building on the tiles.
    Plot(plot::Act),
    /// Put buildings on the ground of the scene.
    Building(building::Act),
    /// A modder's files over the game.
    Outside(outside::Act),
    /// The panel of the light, and something in it.
    LightSettings,
    Lighting(lighting::Act),
    /// The options of the game that have to do with the picture, and something in them.
    GraphicsSettings,
    Graphics(graphics::Act),
    /// The list at the left: there or not.
    List,
    /// The box that finds anything.
    Find,
    ClearSearch,
    Kinds,
    OfKind(usize),
    /// The list shows the build menu of the game, or all assets again.
    Builds(bool),
    /// It has the icons of the game's bar, or rows; and that one of its rows.
    BuildsIcons(bool),
    Built(usize),
    /// What the player can add to a chain of it.
    Adds(chain::Adds),
    /// All buildings of that chain in the picture, as many as it needs.
    ShowsChain(i64),
    /// The regions of the build menu, and one of them.
    Regions,
    Region(usize),
    Filters,
    /// Rows of the list with their files' paths, and in sections.
    Paths,
    Sections,
    /// Without the simpler copies of the models.
    HideLow,
    ClearFilters,
    ShowAllAssets,
    /// The choices beside a field of the filters, one of them, and end that filter.
    Choices(usize),
    Choice(usize, usize),
    EndFilter(usize),
    /// One of the names that a search without an answer may have meant, by its number.
    Meant(usize),
    /// What stands in the start page, by its number.
    Recent(usize),
    Favorite(usize),
    /// Forget what was looked at last in this game.
    ClearRecent,
    /// Star the object on show, or not any more.
    Star,
    Info,
    More,
    /// The one before or after it in the list.
    Neighbour(bool),
    CloseAsset,
    /// Its name or path into the clipboard.
    CopyName,
    CopyPath,
    CopyArchive,
    /// The .cfg that the chosen mesh belongs to.
    OpenOwner,
    /// The scene saved in Blender in place of the object it was made of, and back.
    Compares,
    /// Open or shut the chosen section of the list.
    TurnsSection,
    /// The files that the object needs as a text, instead of the table.
    FullReport,
    /// List only what lies in its folder, or extract that folder.
    OnlyFolder,
    TakesFolder,
    /// That line of the Info panel into the clipboard.
    Copies(usize),
    /// Open that building of that list there, or show all of the list.
    Goes(usize, usize),
    MoreLinks(usize),
    /// The page with the pictures of the object: open it, or all of them again.
    Images,
    /// One of them alone; its path; and which kind to show.
    Image(usize),
    /// Show where the picture that is seen alone stands in the list.
    InList,
    /// The one alone: a channel of it, all of it, or its own size.
    Zoom(super::zoom::Act),
    ImageKinds,
    /// The picture that Blender made of the object.
    Still,
    /// The first pictures of the list.
    Thumbnails,
    OfImages(&'static str),
    /// Open one of the logs.
    Opens(Log),
    /// A text of the object: its .cfg, or what it needs; and whether that is all or only what it
    /// names itself.
    Text(What),
    /// From a picture back to the table that it was opened from, and to the object of that.
    Table,
    Deep,
    /// One picture on, or back, of what moves for itself.
    Frame(bool),
    /// The bar with the numbers of what is on show.
    Details,
    /// The next place of what is looked for in the text, or the one before.
    Finds(bool),
    /// What is marked in the text, or all of it, into the clipboard; and open the file that the
    /// mouse is over, or copy its path.
    CopyMarked,
    CopyText,
    OpenLink,
    CopyLink,
    /// The model itself, in place of its pictures.
    Model,
    Play,
    /// What the object plays: the choices, and one of them; None: what the game lets it play.
    Sequences,
    Sequence(Option<i64>),
    /// Only that model of the object, or all of it.
    OneModel(Option<usize>),
    /// All its models at that detail level; None: the best.
    Level(Option<u8>),
    /// The same for the state that its people show.
    States,
    /// The models of the object, while one of them is on show.
    Models,
    /// The ships that share a hull, and one of them.
    Ships,
    Ship(i64),
    State(i64),
    /// A group and one authored condition bit, or None to clear all preview choices.
    NoriaPreview(Option<(usize, u32)>),
    /// What is left of it when it is destroyed.
    Ruin,
    /// The time line, and where its loop is.
    Goto,
    Time,
    ResetCamera,
    /// Go to the part that was clicked, hide it, show only it, or show all.
    Part(Part),
    /// The tree of the parts of an open model.
    Tree(tree::Act),
    /// The list of all parts; one of its rows, whether that is shown, and what is in it.
    Parts,
    Row(usize),
    Eye(usize),
    OpensRow(usize),
    /// Sort it by the triangles, or by the names; all facts of a part or the usual ones.
    SortParts(bool),
    MoreFacts,
    ClearParts,
    OnlyRow,
    /// The line of times over the picture; the watch for slow pictures.
    Counts,
    Watches,
    FindsLimit,
    /// Light, edges, grid, camera or wireframe as the user wants them.
    Sees(Sees),
    SavePicture,
    CopyPicture,
    /// Look for the games once more, or take the folder that the user has one in.
    FindGames,
    GameFolder,
    /// The tools that take a model apart.
    Exploded,
    /// How high the ground lies: its slider, and back to where it was.
    Ground,
    LevelGround,
    /// The slider of the ground's height is there, or not.
    HasGround,
    /// Session choice of another island for the ground of the region.
    OtherIsland,
    /// Its slider; all together again; the list of directions and one of them; the turntable.
    Explode,
    Together,
    Directions,
    Direction(Direction),
    Turntable,
    /// The slicing plane or the round hole: there or not; its slider, the other side of it, the
    /// list of where it comes from, and one of that.
    Slicing,
    Slice,
    FlipSlice,
    SlicesWith,
    SliceWith(With),
    Shows,
    Show(&'static str),
    Shot(usize),
    LookMenu,
    LightMenu,
    /// Its menu; whether they play; how loud; one of the lists that wait for something.
    SoundMenu,
    Sounds,
    Volume(usize),
    Once(usize),
    /// The page of a sound file: play it, its line and its time.
    Listen,
    Heard,
    HeardTime,
    Wait(VSync),
    FullScreen,
    Keys,
    Theme(usize),
    Larger,
    ResetWindow,
    About,
    /// What each version brought: the change log.
    Changes,
    CheckForUpdates,
    /// A page of the project in the browser.
    Web(&'static str),
    Quit,
    ExtractWhat(usize),
    Extract(Act),
    MoreOptions,
    MoreTools,
    /// Grey, as there is nothing to do it with now.
    NotNow,
}
