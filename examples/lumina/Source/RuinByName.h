#pragma once

// A page whose values and handlers are the PROPERTY()s and FUNCTION()s of an object, found by their names in what Lumina's
// Reflector knows of its class:
//
//     {gold}                               PROPERTY() int32 Gold;
//     {total}                              FUNCTION() int32 Total() const;
//     {{for item, row in items}}          PROPERTY() TVector<SItem> Items;
//     {{for entry in prices}}             PROPERTY() THashMap<FName, int32> Prices;   {{entry.key}} {{entry.value}}
//     on:activated="{{buy(row)}}"           FUNCTION() void Buy(int32 Row);
//     on:activated="{{look(item)}}"         FUNCTION() void Look(SItem Item);
//     value="{{volume}}"                    what's typed is set on PROPERTY() float Volume;
//
// Case and underscores don't count, and neither does the b of bOpen. `Bind = "name"` gives a member another name, and
// `Bind, Change = Function` is called when the page has set one, as in Lumina's own UI. RuinPage.h shows a page with it.

#include "Core/Object/Class.h"
#include "Core/Object/Object.h"
#include "Core/Object/ObjectHandleTyped.h"
#include "Core/Reflection/PropertyText.h"
#include "Core/Reflection/Type/Function.h"
#include "Core/Reflection/Type/LuminaTypes.h"
#include "Core/Reflection/Type/Properties/ArrayProperty.h"
#include "Core/Reflection/Type/Properties/EnumProperty.h"
#include "Core/Reflection/Type/Properties/MapProperty.h"
#include "Core/Reflection/Type/Properties/ObjectProperty.h"
#include "Core/Reflection/Type/Properties/OptionalProperty.h"
#include "Core/Reflection/Type/Properties/StructProperty.h"

#include <ruin_by_name.hpp>

#include <memory>
#include <string>
#include <unordered_map>
#include <vector>

namespace RuinLumina
{
    using namespace Lumina;

    // What Ruin asks about classes, answered by Lumina's reflection. A `ruin::Place` is an FProperty and the object, struct
    // or frame that has it, and a type is a CStruct, or for the entries of a map, its FMapProperty.
    class FLuminaReflection : public ruin::Reflection
    {
    public:
        std::string name_of(const void* Type) override
        {
            const auto Map = Maps.find(Type);
            return Map != Maps.end() ? "an entry of " + Text(Map->second->GetPropertyName()) : NameOf(AsStruct(Type));
        }

        void members_of(const void* Type, std::vector<ruin::Member>& Out) override
        {
            const auto Map = Maps.find(Type);
            if (Map != Maps.end())
            {
                Out.push_back(EntryMember("Key", Map->second->GetKeyProperty()));
                Out.push_back(EntryMember("Value", Map->second->GetValueProperty()));
                return;
            }
            for (const FProperty* Property : AsStruct(Type)->GetProperties())
            {
                ruin::Member Member;
                Member.name = Renamed(Property->GetMetadata("Bind"), Property->GetPropertyName());
                Member.member = Property;
                Member.holds = HoldsOf(Property);
                Member.is_bool = Property->GetType() == EPropertyTypeFlags::Bool;
                Member.can_set = !Property->HasGetter() || Property->HasSetter();
                Out.push_back(Member);
            }
            for (const FFunction* Function : AsStruct(Type)->GetFunctions())
            {
                if (Function->GetReturnParam() == nullptr || !Function->GetArguments().IsEmpty())
                {
                    continue;
                }
                ruin::Member Member;
                Member.name = NameOf(Function);
                Member.member = Function->GetReturnParam();
                Member.method = Function;
                Member.holds = HoldsOf(Function->GetReturnParam());
                Member.can_set = false;
                Member.is_bool = Function->GetReturnParam()->GetType() == EPropertyTypeFlags::Bool;
                Out.push_back(Member);
            }
        }

        void methods_of(const void* Type, std::vector<ruin::Method>& Out) override
        {
            for (const FFunction* Function : AsStruct(Type)->GetFunctions())
            {
                ruin::Method Method;
                Method.name = NameOf(Function);
                Method.method = Function;
                Method.takes = size_t(Function->GetArguments().Num());
                Method.is_static = Function->IsStatic();
                Method.written = NameOf(AsStruct(Type)) + "::" + Text(Function->GetFunctionName()) + "(";
                for (const FProperty* Argument : Function->GetArguments())
                {
                    Method.written += Method.written.back() == '(' ? "" : ", ";
                    Method.written += TypeName(Argument) + " " + Text(Argument->GetPropertyName());
                }
                Method.written += ")";
                Out.push_back(Method);
            }
        }

        std::string declare_member(const std::string& Name) override { return "PROPERTY() int32 " + Name + " = 0;"; }

        std::string declare_method(const std::string& Name, size_t Takes, bool bHandler) override
        {
            std::string Out = (bHandler ? "FUNCTION() void " : "FUNCTION() FString ") + Name + "(";
            for (size_t I = 0; I < Takes; ++I)
            {
                Out += (I == 0 ? "int32 " : ", int32 ") + std::string(1, char('A' + I));
            }
            return Out + ");";
        }

        ruin::Place work_out(const ruin::Member& Member, void* Object) override
        {
            // An entry's Key or Value.
            if (Member.method == &KeyOf || Member.method == &ValueOf)
            {
                const FEntry* Entry = static_cast<const FEntry*>(Object);
                return { Member.member, Member.method == &KeyOf ? const_cast<void*>(Entry->Key) : Entry->Value };
            }
            const FFunction* Function = static_cast<const FFunction*>(Member.method);
            std::unique_ptr<FFunctionFrame>& Frame = Answers[Function];
            // Its last answer is let go of first: a function assigns or constructs its answer, as it likes.
            Frame.reset();
            Frame = std::make_unique<FFunctionFrame>(*Function);
            Frame->Invoke(Function->IsStatic() ? nullptr : Object);
            return { Member.member, Frame->GetMemory() };
        }

        void read(ruin::Place Place, ruin::Value& Out) override
        {
            const FProperty* Property = nullptr;
            const void* Value = Find(Place, Property);
            if (Value == nullptr)
            {
                Out.clear();
                return;
            }
            switch (Property->GetType())
            {
            case EPropertyTypeFlags::Bool: Out.set_bool(*static_cast<const bool*>(Value)); break;
            case EPropertyTypeFlags::Float: Out.set_float(*static_cast<const float*>(Value)); break;
            case EPropertyTypeFlags::Double: Out.set_number(*static_cast<const double*>(Value)); break;
            case EPropertyTypeFlags::Int8:
            case EPropertyTypeFlags::Int16:
            case EPropertyTypeFlags::Int32:
            case EPropertyTypeFlags::Int64:
                Out.set_number(double(static_cast<const FNumericProperty*>(Property)->GetSignedIntPropertyValue(Value)));
                break;
            case EPropertyTypeFlags::UInt8:
            case EPropertyTypeFlags::UInt16:
            case EPropertyTypeFlags::UInt32:
            case EPropertyTypeFlags::UInt64:
            case EPropertyTypeFlags::Entity:
                Out.set_number(double(static_cast<const FNumericProperty*>(Property)->GetUnsignedIntPropertyValue(Value)));
                break;
            case EPropertyTypeFlags::String:
            {
                const FString& String = *static_cast<const FString*>(Value);
                Out.set_text(*String, size_t(String.Len()));
                break;
            }
            case EPropertyTypeFlags::Name:
            {
                const FName& Name = *static_cast<const FName*>(Value);
                Out.set_text(*Name, size_t(Name.Len()));
                break;
            }
            case EPropertyTypeFlags::Enum:
            case EPropertyTypeFlags::SoftObject:
            {
                const FString String = Lumina::Reflection::ToText(Property, Container(Property, Value));
                Out.set_text(*String, size_t(String.Len()));
                break;
            }
            // Of these a page asks only whether there's one.
            case EPropertyTypeFlags::Object: Out.set_bool(ObjectAt(Value) != nullptr); break;
            case EPropertyTypeFlags::Struct: Out.set_bool(true); break;
            default: Out.clear(); break;
            }
        }

        bool write(ruin::Place Place, const ruin::Value& Value) override
        {
            const FProperty* Property = static_cast<const FProperty*>(Place.member);
            // Made apart, so that a value it can't be leaves the object as it was.
            FScratch Now(Property);
            std::string Wrong;
            if (!Set(Property, Now.At, Value, Wrong))
            {
                return false;
            }
            void* At = Property->GetValuePtr<void>(Place.in);
            const FFunction* Change = ChangeOf(Property);
            FScratch Was(Property);
            if (Change != nullptr)
            {
                Property->HasGetter() ? Property->CallGetter(Place.in, Was.At) : Property->CopyCompleteValue(Was.At, At);
            }
            Property->HasSetter() ? Property->CallSetter(Place.in, Now.At) : Property->CopyCompleteValue(At, Now.At);
            if (Change != nullptr)
            {
                FFunctionFrame Frame(*Change);
                const TSpan<FProperty* const> Takes = Change->GetArguments();
                if (Takes.Num() == 2)
                {
                    Takes[0]->CopyCompleteValue(Takes[0]->GetValuePtr<void>(Frame.GetMemory()), Was.At);
                    Takes[1]->CopyCompleteValue(Takes[1]->GetValuePtr<void>(Frame.GetMemory()), Now.At);
                }
                Frame.Invoke(Place.in);
            }
            return true;
        }

        ruin::Object record(ruin::Place Place) override
        {
            if (Maps.count(Place.member) != 0)
            {
                return { Place.member, Place.in, false };
            }
            const FProperty* Property = nullptr;
            const void* Value = Find(Place, Property);
            if (Value == nullptr)
            {
                return {};
            }
            if (Property->GetType() == EPropertyTypeFlags::Struct)
            {
                return { static_cast<const FStructProperty*>(Property)->GetStruct(), const_cast<void*>(Value), false };
            }
            if (Property->GetType() == EPropertyTypeFlags::Object)
            {
                CObject* Object = ObjectAt(Value);
                return { Object != nullptr ? static_cast<const CStruct*>(Object->GetClass()) : nullptr, Object, true };
            }
            return {};
        }

        ruin::Holds rows_hold(const ruin::Member& List) override
        {
            const FProperty* Property = Unwrapped(static_cast<const FProperty*>(List.member));
            return Property->GetType() == EPropertyTypeFlags::Map
                       ? ruin::Holds::Record
                       : HoldsOf(static_cast<const FArrayProperty*>(Property)->GetInternalProperty());
        }

        size_t count(ruin::Place List) override
        {
            const FProperty* Property = nullptr;
            const void* Value = Find(List, Property);
            if (Value == nullptr)
            {
                return 0;
            }
            if (Property->GetType() == EPropertyTypeFlags::Vector)
            {
                return size_t(static_cast<const FArrayProperty*>(Property)->Num(Value));
            }
            return EntriesOf(static_cast<const FMapProperty*>(Property), const_cast<void*>(Value)).size();
        }

        ruin::Place row(ruin::Place List, size_t Row) override
        {
            const FProperty* Property = nullptr;
            void* Value = const_cast<void*>(Find(List, Property));
            if (Property->GetType() == EPropertyTypeFlags::Vector)
            {
                const FArrayProperty* Array = static_cast<const FArrayProperty*>(Property);
                return { Array->GetInternalProperty(), Container(Array->GetInternalProperty(), Array->GetAt(Value, int32(Row))) };
            }
            return { Property, &Entries[Value][Row] };
        }

        bool call(const ruin::Method& Method, void* Object, const std::vector<ruin::Argument>& Arguments, ruin::Value& Answer,
                  std::string& Wrong) override
        {
            const FFunction* Function = static_cast<const FFunction*>(Method.method);
            FFunctionFrame Frame(*Function);
            const TSpan<FProperty* const> Takes = Function->GetArguments();
            for (int32 I = 0; I < Takes.Num(); ++I)
            {
                if (!Give(Takes[I], Takes[I]->GetValuePtr<void>(Frame.GetMemory()), Arguments[size_t(I)], Method, Wrong))
                {
                    return false;
                }
            }
            Frame.Invoke(Function->IsStatic() ? nullptr : Object);
            if (Function->GetReturnParam() != nullptr)
            {
                read({ Function->GetReturnParam(), Frame.GetMemory() }, Answer);
            }
            return true;
        }

        // A type as its class writes it.
        static std::string TypeName(const FProperty* Property)
        {
            switch (Property->GetType())
            {
            case EPropertyTypeFlags::Int8: return "int8";
            case EPropertyTypeFlags::Int16: return "int16";
            case EPropertyTypeFlags::Int32: return "int32";
            case EPropertyTypeFlags::Int64: return "int64";
            case EPropertyTypeFlags::UInt8: return "uint8";
            case EPropertyTypeFlags::UInt16: return "uint16";
            case EPropertyTypeFlags::UInt32: return "uint32";
            case EPropertyTypeFlags::UInt64: return "uint64";
            case EPropertyTypeFlags::Float: return "float";
            case EPropertyTypeFlags::Double: return "double";
            case EPropertyTypeFlags::Bool: return "bool";
            case EPropertyTypeFlags::Name: return "FName";
            case EPropertyTypeFlags::String: return "FString";
            case EPropertyTypeFlags::Entity: return "ECS::FEntity";
            case EPropertyTypeFlags::Enum: return Text(static_cast<const FEnumProperty*>(Property)->GetEnum()->GetName());
            case EPropertyTypeFlags::Struct: return NameOf(static_cast<const FStructProperty*>(Property)->GetStruct());
            case EPropertyTypeFlags::Object:
            {
                const CClass* Class = static_cast<const FObjectProperty*>(Property)->GetPropertyClass();
                return (Class != nullptr ? NameOf(Class) : std::string("CObject")) + "*";
            }
            case EPropertyTypeFlags::Vector:
                return "TVector<" + TypeName(static_cast<const FArrayProperty*>(Property)->GetInternalProperty()) + ">";
            case EPropertyTypeFlags::Optional:
                return "TOptional<" + TypeName(static_cast<const FOptionalProperty*>(Property)->GetInternalProperty()) + ">";
            case EPropertyTypeFlags::Map:
                return "THashMap<" + TypeName(static_cast<const FMapProperty*>(Property)->GetKeyProperty()) + ", " +
                       TypeName(static_cast<const FMapProperty*>(Property)->GetValueProperty()) + ">";
            default: return PropertyTypeToString(Property->GetType());
            }
        }

    private:
        // A pair of a map.
        struct FEntry
        {
            const void* Key = nullptr;
            void*       Value = nullptr;
            ruin::Value Order;
        };

        // A value of a property's type, of its own.
        struct FScratch
        {
            explicit FScratch(const FProperty* InProperty)
                : Property(InProperty)
                , Memory(new uint8[InProperty->GetElementSize() + FFunction::kFrameAlignment]())
            {
                const uintptr_t From = reinterpret_cast<uintptr_t>(Memory.get());
                const uintptr_t Align = FFunction::kFrameAlignment;
                At = reinterpret_cast<void*>((From + Align - 1) / Align * Align);
                Property->ConstructValue(At);
            }
            ~FScratch() { Property->DestructValue(At); }
            LE_NO_COPYMOVE(FScratch);

            const FProperty*         Property;
            std::unique_ptr<uint8[]> Memory;
            void*                    At = nullptr;
        };

        static const CStruct* AsStruct(const void* Type) { return static_cast<const CStruct*>(Type); }

        static std::string Text(const FName& Name) { return std::string(*Name, size_t(Name.Len())); }

        // C#'s classes have their namespace in their name.
        static std::string NameOf(const CStruct* Struct)
        {
            const std::string Name = Text(Struct->GetName());
            const size_t Dot = Name.rfind('.');
            return Dot == std::string::npos ? Name : Name.substr(Dot + 1);
        }

        // A property's getter in C# is get_Name.
        static std::string NameOf(const FFunction* Function)
        {
            const std::string Name = Text(Function->GetFunctionName());
            return Renamed(Function->GetMetadata("Bind"), Name.rfind("get_", 0) == 0 ? FName(Name.c_str() + 4) : Function->GetFunctionName());
        }

        static std::string Renamed(FCStringView To, const FName& Name)
        {
            return To.IsEmpty() ? Text(Name) : std::string(To.GetData(), size_t(To.Len()));
        }

        // What an optional's is when it has one.
        static const FProperty* Unwrapped(const FProperty* Property)
        {
            while (Property->GetType() == EPropertyTypeFlags::Optional)
            {
                Property = static_cast<const FOptionalProperty*>(Property)->GetInternalProperty();
            }
            return Property;
        }

        static ruin::Holds HoldsOf(const FProperty* Property)
        {
            Property = Unwrapped(Property);
            switch (Property->GetType())
            {
            case EPropertyTypeFlags::Struct:
            case EPropertyTypeFlags::Object: return ruin::Holds::Record;
            case EPropertyTypeFlags::Vector:
            case EPropertyTypeFlags::Map: return ruin::Holds::List;
            case EPropertyTypeFlags::Class:
            case EPropertyTypeFlags::SubStruct:
            case EPropertyTypeFlags::Delegate:
            case EPropertyTypeFlags::InstancedStruct:
            case EPropertyTypeFlags::ComponentRef: return ruin::Holds::Other;
            default: return ruin::Holds::Value;
            }
        }

        ruin::Member EntryMember(const char* Name, const FProperty* Property)
        {
            ruin::Member Member;
            Member.name = Name;
            Member.member = Property;
            Member.method = Name[0] == 'K' ? &KeyOf : &ValueOf;
            Member.holds = HoldsOf(Property);
            Member.can_set = Name[0] != 'K'; // The map finds its entries by those.
            return Member;
        }

        // What a property would be a member of for its value to be at `Value`.
        static void* Container(const FProperty* Property, const void* Value)
        {
            return const_cast<uint8*>(static_cast<const uint8*>(Value)) - Property->Offset;
        }

        // Where a place's value is, and of what type, or null for an optional with none.
        const void* Find(ruin::Place Place, const FProperty*& Property)
        {
            Property = static_cast<const FProperty*>(Place.member);
            if (Property == nullptr || Place.in == nullptr)
            {
                return nullptr;
            }
            void* Value = Place.in;
            if (Property->HasGetter())
            {
                std::unique_ptr<FScratch>& Got = Gotten[Property];
                if (!Got)
                {
                    Got = std::make_unique<FScratch>(Property);
                }
                Property->CallGetter(Place.in, Got->At);
                Value = Got->At;
            }
            else
            {
                Value = Property->GetValuePtr<void>(Place.in);
            }
            while (Property->GetType() == EPropertyTypeFlags::Optional)
            {
                const FOptionalProperty* Optional = static_cast<const FOptionalProperty*>(Property);
                if (!Optional->IsSet(Value))
                {
                    return nullptr;
                }
                Value = Optional->GetValue(Value);
                Property = Optional->GetInternalProperty();
            }
            return Value;
        }

        static CObject* ObjectAt(const void* Value) { return static_cast<const TStrongObjectPtr<CObject>*>(Value)->Get(); }

        // A map's entries, by their keys: its own order changes as it grows.
        std::vector<FEntry>& EntriesOf(const FMapProperty* Map, void* Value)
        {
            Maps[Map] = Map;
            std::vector<FEntry>& Out = Entries[Value];
            Out.clear();
            Map->ForEach(Value, [&](const void* Key, void* At) { Out.push_back({ Key, At, {} }); });
            const FProperty* Key = Map->GetKeyProperty();
            for (FEntry& Entry : Out)
            {
                read({ Key, Container(Key, Entry.Key) }, Entry.Order);
                // As the places of members, which are where they'd be in a class.
                Entry.Key = Container(Key, Entry.Key);
                Entry.Value = Container(Map->GetValueProperty(), Entry.Value);
            }
            std::sort(Out.begin(), Out.end(), [](const FEntry& A, const FEntry& B)
            {
                return A.Order.kind == ruin::Value::Kind::Text ? A.Order.text < B.Order.text : A.Order.number < B.Order.number;
            });
            return Out;
        }

        // The function that `Change = Name` says to call when the page has set a property: it takes nothing, or what it was
        // and what it is.
        static const FFunction* ChangeOf(const FProperty* Property)
        {
            const FCStringView Name = Property->GetMetadata("Change");
            const CStruct* Owner = Property->GetOwnerStruct();
            if (Name.IsEmpty() || Owner == nullptr)
            {
                return nullptr;
            }
            const FFunction* Change = Owner->FindFunction(FName(Name.GetData()));
            if (Change == nullptr)
            {
                return nullptr;
            }
            const TSpan<FProperty* const> Takes = Change->GetArguments();
            return Takes.IsEmpty() || (Takes.Num() == 2 && Takes[0]->HasSameValueType(Property) && Takes[1]->HasSameValueType(Property))
                       ? Change
                       : nullptr;
        }

        template <typename T>
        static bool SetNumber(void* At, const ruin::Value& Value)
        {
            return Value.to(*static_cast<T*>(At));
        }

        // Sets a plain value, or returns false where it's none of the property's.
        static bool Set(const FProperty* Property, void* At, const ruin::Value& Value, std::string& Wrong)
        {
            switch (Property->GetType())
            {
            case EPropertyTypeFlags::Int8: return SetNumber<int8>(At, Value);
            case EPropertyTypeFlags::Int16: return SetNumber<int16>(At, Value);
            case EPropertyTypeFlags::Int32: return SetNumber<int32>(At, Value);
            case EPropertyTypeFlags::Int64: return SetNumber<int64>(At, Value);
            case EPropertyTypeFlags::UInt8: return SetNumber<uint8>(At, Value);
            case EPropertyTypeFlags::UInt16: return SetNumber<uint16>(At, Value);
            case EPropertyTypeFlags::Entity:
            case EPropertyTypeFlags::UInt32: return SetNumber<uint32>(At, Value);
            case EPropertyTypeFlags::UInt64: return SetNumber<uint64>(At, Value);
            case EPropertyTypeFlags::Float: return SetNumber<float>(At, Value);
            case EPropertyTypeFlags::Double: return SetNumber<double>(At, Value);
            case EPropertyTypeFlags::Bool:
                *static_cast<bool*>(At) = Value.is_true();
                return true;
            case EPropertyTypeFlags::String:
            case EPropertyTypeFlags::Name:
            case EPropertyTypeFlags::Enum:
            case EPropertyTypeFlags::SoftObject:
            {
                const std::string Text = Value.to_text();
                return Lumina::Reflection::FromText(Property, Container(Property, At), FStringView(Text.data(), int32(Text.size())));
            }
            case EPropertyTypeFlags::Optional:
            {
                const FOptionalProperty* Optional = static_cast<const FOptionalProperty*>(Property);
                FScratch Inner(Optional->GetInternalProperty());
                if (!Set(Inner.Property, Inner.At, Value, Wrong))
                {
                    return false;
                }
                Optional->SetValue(At, Inner.At);
                return true;
            }
            default: return false;
            }
        }

        // Puts what the page gives into a call's frame.
        bool Give(const FProperty* Takes, void* At, const ruin::Argument& Given, const ruin::Method& Method, std::string& Wrong)
        {
            const FProperty* Whole = Takes;
            if (Takes->GetType() == EPropertyTypeFlags::Optional && Given.is_record)
            {
                const FOptionalProperty* Optional = static_cast<const FOptionalProperty*>(Takes);
                FScratch Inner(Optional->GetInternalProperty());
                if (!Give(Inner.Property, Inner.At, Given, Method, Wrong))
                {
                    return false;
                }
                Optional->SetValue(At, Inner.At);
                return true;
            }
            const EPropertyTypeFlags Type = Takes->GetType();
            if (Type == EPropertyTypeFlags::Struct)
            {
                const CStruct* Struct = static_cast<const FStructProperty*>(Takes)->GetStruct();
                const ruin::Object Item = Given.is_record ? record(Given.place) : ruin::Object();
                if (Item.at != nullptr && !Item.stays && Maps.count(Item.type) == 0 && AsStruct(Item.type)->IsChildOf(Struct))
                {
                    if (Takes->IsOutParam())
                    {
                        Wrong = Method.written + " takes a copy, so what it changes would be lost. Take " + NameOf(Struct) +
                                " by value, or name the item's row, {{for item, row in items}}, and give it that";
                        return false;
                    }
                    Takes->CopyCompleteValue(At, Item.at);
                    return true;
                }
            }
            else if (Type == EPropertyTypeFlags::Object)
            {
                const CClass* Class = static_cast<const FObjectProperty*>(Takes)->GetPropertyClass();
                const ruin::Object Item = Given.is_record ? record(Given.place) : ruin::Object();
                const bool bNone = Given.is_record ? Item.at == nullptr : Given.value.kind == ruin::Value::Kind::Nothing;
                if (bNone || (Item.stays && (Class == nullptr || AsStruct(Item.type)->IsChildOf(Class))))
                {
                    *static_cast<TStrongObjectPtr<CObject>*>(At) = static_cast<CObject*>(Item.at);
                    return true;
                }
            }
            else if (!Given.is_record && Set(Takes, At, Given.value, Wrong))
            {
                return true;
            }
            const bool bNumber = Type >= EPropertyTypeFlags::Int8 && Type <= EPropertyTypeFlags::Double;
            Wrong = ruin::wrong_argument(*this, Given, Method, TypeName(Whole), bNumber);
            return false;
        }

        // What says of an entry's member which it is.
        static inline const char KeyOf = 'K';
        static inline const char ValueOf = 'V';

        std::unordered_map<const void*, const FMapProperty*>                   Maps;
        std::unordered_map<const void*, std::vector<FEntry>>                   Entries;
        std::unordered_map<const FFunction*, std::unique_ptr<FFunctionFrame>> Answers;
        std::unordered_map<const FProperty*, std::unique_ptr<FScratch>>        Gotten;
    };
}
