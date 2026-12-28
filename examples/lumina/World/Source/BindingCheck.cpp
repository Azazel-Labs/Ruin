#include "BindingCheck.h"

#include "RuinByName.h"

#include <cstdio>

namespace Lumina
{
    namespace
    {
        std::string Text(const FString& From) { return std::string(*From, size_t(From.Len())); }
    }

    FString CBindingCheck::Coins(int32 Count) const { return FString((std::to_string(Count) + "c").c_str()); }

    void CBindingCheck::Drop(int32 Row)
    {
        Did += "drop " + Text(Things[Row].Name) + ";";
        Things.RemoveAt(Row);
    }

    void CBindingCheck::Look(SCheckThing Thing) { Did += "look " + Text(Thing.Name) + " " + std::to_string(Thing.Price) + ";"; }

    void CBindingCheck::Hear(CCheckBird* Bird)
    {
        Did += "hear " + Text(Bird->Song) + ";";
        Bird->Song = "caw";
    }

    void CBindingCheck::Pick(int32 Number, ECheckMood How, bool bSure)
    {
        Did += "pick " + std::to_string(Number) + (How == ECheckMood::Calm ? " calm" : " cross") + (bSure ? " sure;" : ";");
    }

    void CBindingCheck::Take(FName Key, SCheckThing Thing) { Did += "take " + std::string(*Key) + " " + Text(Thing.Name) + ";"; }

    void CBindingCheck::NameChanged(FString Was, FString Now) { Did += Text(Was) + " to " + Text(Now) + ";"; }
}

namespace
{
    using namespace Lumina;

    int Failures = 0;

    void Check(const std::string& Is, const std::string& Wanted, int Line)
    {
        if (Is != Wanted)
        {
            std::printf("BindingCheck.cpp:%d: \"%s\", not \"%s\"\n", Line, Is.c_str(), Wanted.c_str());
            ++Failures;
        }
    }
#define CHECK(Is, Wanted) Check(Is, Wanted, __LINE__)

    struct FPage
    {
        RuinLumina::FLuminaReflection   Reflection;
        TStrongObjectPtr<CBindingCheck> Game;
        std::string                     Said;
        RuinDocument*                   Document = nullptr;
        std::unique_ptr<ruin::ByName>   Binding;

        FPage(const TStrongObjectPtr<CBindingCheck>& InGame, const char* Html)
            : Game(InGame), Document(ruin_document_from_html(Html, RUIN_NUL))
        {
            Binding = std::make_unique<ruin::ByName>(Reflection, Document, ruin::Object{ static_cast<const CStruct*>(Game->GetClass()), Game.Get(), true },
                                                     [this](const std::string& Line) { Said += Line + "\n"; });
            Frame();
        }

        ~FPage()
        {
            Binding.reset();
            ruin_document_free(Document);
        }

        void Frame()
        {
            Binding->take_events();
            Binding->flush();
            ruin_document_update(Document, 800, 800, 1.0f);
        }

        std::string Text(const char* Id)
        {
            const RuinStr All = ruin_document_text_content(Document, ruin_document_element(Document, Id, RUIN_NUL));
            return std::string(All.ptr, All.len);
        }

        void Press(const char* Id)
        {
            ruin_document_focus(Document, 1, ruin_document_element(Document, Id, RUIN_NUL));
            ruin_document_key(Document, "Enter", RUIN_NUL, "", 0, true, false, 0);
            ruin_document_key(Document, "Enter", RUIN_NUL, "", 0, false, false, 0);
            Frame();
        }

        void Type(const char* Id, const char* Letters)
        {
            ruin_document_focus(Document, 1, ruin_document_element(Document, Id, RUIN_NUL));
            ruin_document_key(Document, "a", RUIN_NUL, "", 0, true, false, RUIN_MOD_CTRL);
            ruin_document_text(Document, Letters, RUIN_NUL);
            Frame();
        }
    };

    TStrongObjectPtr<CBindingCheck> MakeGame()
    {
        TStrongObjectPtr<CBindingCheck> Game = NewObject<CBindingCheck>(nullptr, "BindingCheck", FGuid::New(), OF_Transient);
        Game->Things = { { "Lamp", 12 }, { "Rope", 5 }, { "Map", 40 } };
        Game->Best = { "Crown", 900 };
        Game->Numbers = { 7, 8 };
        Game->Prices.Add("Oil", 4);
        Game->Prices.Add("Ink", 9);
        Game->Stock.Add(30, SCheckThing{ "Axe", 7 });
        Game->Stock.Add(4, SCheckThing{ "Saw", 8 });
        for (int I = 0; I < 2; ++I)
        {
            Game->Birds.Add(NewObject<CCheckBird>(nullptr, "Bird", FGuid::New(), OF_Transient));
        }
        return Game;
    }
}

int CheckBinding()
{
    FPage Page(MakeGame(), R"html(<body style="margin: 0; font: 16px sans-serif">
<p id="values">{{max_health}} {{maxHealth}} {{speed}} {{open ? 'open' : 'shut'}} {{title}} {{place}} {{mood}} {{total}} {{coins(total)}}</p>
<p id="records">{{best.name}} {{best.price}} {{maybe}}|{{chosen ? 'yes' : 'no'}} {{chosen.song}}</p>
<p id="bears">{{bears(55)}} {{twice(4)}}</p>
<p id="things"><button data-for="thing, row in things" data-attr-id="thing.name" data-on-activated="drop(row)">{{row}} {{thing.name}} {{thing.price}};</button></p>
<p><button data-for="thing in things" data-attr-id="'look-' + thing.name" data-on-activated="look(thing)">Look</button></p>
<p id="numbers"><button data-for="n in numbers" data-attr-id="'n' + n" data-on-activated="pick(n, 'Calm', true)">{{n}};</button></p>
<p id="birds"><button data-for="bird, i in birds" data-attr-id="'bird-' + i" data-on-activated="hear(bird)">{{bird.song}};</button></p>
<p id="prices"><i data-for="entry in prices">{{entry.key}} {{entry.value}};</i></p>
<p id="stock"><button data-for="entry in stock" data-attr-id="'stock-' + entry.key" data-on-activated="take(entry.key, entry.value)">{{entry.key}} {{entry.value.name}};</button></p>
<input id="nick" data-value="nick"><input id="volume" data-value="volume">
</body>)html");
    CBindingCheck& Game = *Page.Game;
    CHECK(Page.Said, "");
    CHECK(Page.Text("values"), "60 60 0.1 open Ada Quay Cross 63 63c");
    CHECK(Page.Text("records"), "Crown 900 |no ");
    CHECK(Page.Text("things"), "0 Lamp 12;1 Rope 5;2 Map 40;");
    CHECK(Page.Text("bears"), "true 8");
    CHECK(Page.Text("numbers"), "7;8;");
    CHECK(Page.Text("birds"), "coo;coo;");
    CHECK(Page.Text("prices"), "Ink 9;Oil 4;");
    CHECK(Page.Text("stock"), "4 Saw;30 Axe;");

    // What changes is on the page a frame later, and nobody has to say so.
    Game.MaxHealth = 50;
    Game.bOpen = false;
    Game.Maybe = 3;
    Game.Chosen = Game.Birds[1];
    Game.Mood = ECheckMood::Calm;
    Page.Frame();
    CHECK(Page.Text("values"), "50 50 0.1 shut Ada Quay Calm 53 53c");
    // A function that reads the object is asked again each frame, and a static one only about another number.
    CHECK(Page.Text("bears"), "false 8");
    CHECK(std::to_string(CBindingCheck::Asked), "1");
    CHECK(Page.Text("records"), "Crown 900 3|yes coo");

    // Each argument is what it is in the game, and what was drawn, though the game has changed its list since.
    Page.Press("look-Map");
    Page.Press("n8");
    Page.Press("bird-1");
    Page.Press("stock-30");
    Game.Things.RemoveAt(0);
    Page.Press("Rope");
    CHECK(Game.Did, "look Map 40;pick 8 calm sure;hear coo;take 30 Axe;drop Rope;");
    CHECK(Page.Text("birds"), "coo;caw;");
    CHECK(Page.Text("things"), "0 Map 40;");

    Game.Did.clear();
    Page.Type("nick", "Grace");
    Page.Type("volume", "70");
    // No byte has this, so the game keeps its own.
    Page.Type("volume", "700");
    CHECK(Game.Did, "Al to Grace;");
    CHECK(std::string(*Game.Nick), "Grace");
    CHECK(std::to_string(Game.Volume), "70");
    CHECK(Page.Said, "");

    FPage Wrong(MakeGame(), R"html(<p>{{helth}} {{max_helth}} {{weather}}</p>
<p data-for="thing in things">{{thing.prise}}</p>
<button id="a" data-on-activated="sell(1)">Sell</button><button data-on-activated="drop()">Drop</button>
<button data-for="thing in things" data-attr-id="thing.name" data-on-activated="drop(thing)">{{thing.name}}</button>)html");
    Wrong.Press("Lamp");
    for (const char* Wanted : { "`max_helth`: CBindingCheck has no MaxHelth. Did you mean MaxHealth?",
                                "`weather`: CBindingCheck has no Weather. It would be: PROPERTY() int32 Weather = 0;",
                                "`.prise`: SCheckThing has no Prise. Did you mean Price?",
                                "`sell()`: CBindingCheck has no method Sell. It would be: FUNCTION() void Sell(int32 A);",
                                "`drop()`: it's given 0 values here, and CBindingCheck::Drop(int32 Row) takes 1",
                                "`drop()`: was given SCheckThing, and CBindingCheck::Drop(int32 Row) takes int32. For its row, name it, " })
    {
        if (Wrong.Said.find(Wanted) == std::string::npos)
        {
            std::printf("Nothing said \"%s\". It said:\n%s", Wanted, Wrong.Said.c_str());
            ++Failures;
        }
    }
    std::printf(Failures == 0 ? "A page found every kind of member and function in a Lumina class\n" : "%d checks failed\n", Failures);
    std::fflush(stdout);
    return Failures;
}
