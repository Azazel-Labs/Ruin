// A page whose values and handlers are the UPROPERTY()s and UFUNCTION()s of an object, or a Blueprint's variables and
// functions, found by their names in what Unreal's reflection knows of its class: what URuinViewBase::Bind uses, and FRuinPage::Bind in the plugin
// that's C++ alone, to which `cargo xtask kit` copies this file.
//
//     {gold}                               UPROPERTY() int32 Gold;
//     {total}                              UFUNCTION() int32 Total() const;
//     {{for item, row in items}}          UPROPERTY() TArray<FShopItem> Items;
//     {{for entry in prices}}             UPROPERTY() TMap<FName, int32> Prices;   {{entry.key}} {{entry.value}}
//     on:activated="{{buy(row)}}"           UFUNCTION() void Buy(int32 Row);
//     on:activated="{{look(item)}}"         UFUNCTION() void Look(FShopItem Item);
//     value="{{volume}}"                    what's typed is set on UPROPERTY() float Volume;

#pragma once

#include "CoreMinimal.h"
#include "UObject/Class.h"
#include "UObject/EnumProperty.h"
#include "UObject/PropertyOptional.h"
#include "UObject/SoftObjectPtr.h"
#include "UObject/TextProperty.h"
#include "UObject/UnrealType.h"

THIRD_PARTY_INCLUDES_START
#include <ruin_by_name.hpp>
THIRD_PARTY_INCLUDES_END

/**
 * What Ruin asks about classes, answered by Unreal's reflection. A ruin::Place is an FProperty and the object, struct or
 * call that has it, and a type is a UStruct, or for the entries of a map, its FMapProperty.
 */
class FRuinReflection : public ruin::Reflection
{
public:
	explicit FRuinReflection(const UClass* Game) : bBlueprint(!Game->HasAnyClassFlags(CLASS_Native)) {}

	virtual std::string name_of(const void* Type) override
	{
		const FMapProperty* const* Map = Maps.Find(Type);
		return Map ? "an entry of " + NameOf(*Map) : NameOf(AsStruct(Type));
	}

	virtual void members_of(const void* Type, std::vector<ruin::Member>& Out) override
	{
		if (const FMapProperty* const* Map = Maps.Find(Type))
		{
			Out.push_back(MemberOf("Key", (*Map)->KeyProp));
			Out.back().can_set = false; // The map finds its entries by those.
			Out.push_back(MemberOf("Value", (*Map)->ValueProp));
			return;
		}
		for (TFieldIterator<FProperty> It(AsStruct(Type)); It; ++It) { Out.push_back(MemberOf(NameOf(*It), *It)); }
		for (TFieldIterator<UFunction> It(AsStruct(Type)); It; ++It)
		{
			TArray<FProperty*> Takes;
			const FProperty* Gives = Signature(*It, Takes);
			if (!Gives || !Takes.IsEmpty()) { continue; }
			ruin::Member Member = MemberOf(Text(It->GetName()), Gives);
			Member.method = *It;
			Member.can_set = false;
			Out.push_back(Member);
		}
	}

	virtual void methods_of(const void* Type, std::vector<ruin::Method>& Out) override
	{
		for (TFieldIterator<UFunction> It(AsStruct(Type)); It; ++It)
		{
			if (It->HasAnyFunctionFlags(FUNC_Delegate)) { continue; }
			TArray<FProperty*> Takes;
			Signature(*It, Takes);
			ruin::Method Method;
			Method.name = Text(It->GetName());
			Method.method = *It;
			Method.takes = (size_t)Takes.Num();
			Method.is_static = It->HasAnyFunctionFlags(FUNC_Static);
			Method.written = NameOf(AsStruct(Type)) + "::" + Method.name + "(";
			for (const FProperty* Take : Takes)
			{
				if (Take != Takes[0]) { Method.written += ", "; }
				Method.written += TypeName(Take) + " " + NameOf(Take);
			}
			Method.written += ")";
			Out.push_back(Method);
		}
	}

	virtual std::string declare_member(const std::string& Name) override
	{
		return bBlueprint ? "a variable named " + Name : "UPROPERTY() int32 " + Name + " = 0;";
	}

	virtual std::string declare_method(const std::string& Name, size_t Takes, bool bHandler) override
	{
		if (bBlueprint)
		{
			return (bHandler ? "an event or a function named " : "a function named ") + Name + " with " + std::to_string(Takes) +
				(Takes == 1 ? " input" : " inputs") + (bHandler ? "" : " and an output");
		}
		std::string Out = (bHandler ? "UFUNCTION() void " : "UFUNCTION() FString ") + Name + "(";
		for (size_t I = 0; I < Takes; ++I) { Out += (I == 0 ? "int32 " : ", int32 ") + std::string(1, (char)('A' + I)); }
		return Out + ");";
	}

	virtual ruin::Place work_out(const ruin::Member& Member, void* Object) override
	{
		UFunction* Function = AsFunction(Member.method);
		TUniquePtr<FCall>& Answer = Answers.FindOrAdd(Function);
		Answer = MakeUnique<FCall>(Function);
		static_cast<UObject*>(Object)->ProcessEvent(Function, Answer->Memory);
		return { Member.member, Answer->Memory };
	}

	virtual void read(ruin::Place Place, ruin::Value& Out) override
	{
		const FProperty* Property = nullptr;
		const void* Value = Find(Place, Property);
		if (!Value)
		{
			Out.clear();
		}
		else if (const FBoolProperty* Bool = CastField<FBoolProperty>(Property))
		{
			Out.set_bool(Bool->GetPropertyValue(Value));
		}
		else if (const FFloatProperty* Float = CastField<FFloatProperty>(Property))
		{
			Out.set_float(Float->GetPropertyValue(Value));
		}
		else if (const UEnum* Enum = EnumOf(Property))
		{
			SetText(Out, Enum->GetAuthoredNameStringByValue(NumberOf(Property)->GetSignedIntPropertyValue(Value)));
		}
		else if (const FNumericProperty* Number = CastField<FNumericProperty>(Property))
		{
			Out.set_number(Number->IsFloatingPoint() ? Number->GetFloatingPointPropertyValue(Value)
				: Number->IsA<FUInt64Property>()	 ? (double)Number->GetUnsignedIntPropertyValue(Value)
													 : (double)Number->GetSignedIntPropertyValue(Value));
		}
		else if (const FStrProperty* String = CastField<FStrProperty>(Property))
		{
			SetText(Out, String->GetPropertyValue(Value));
		}
		else if (const FNameProperty* Name = CastField<FNameProperty>(Property))
		{
			SetText(Out, Name->GetPropertyValue(Value).ToString());
		}
		else if (const FTextProperty* Localized = CastField<FTextProperty>(Property))
		{
			SetText(Out, Localized->GetPropertyValue(Value).ToString());
		}
		else if (const FSoftObjectProperty* Soft = CastField<FSoftObjectProperty>(Property))
		{
			SetText(Out, Soft->GetPropertyValue(Value).ToString());
		}
		// Of these a page asks only whether there's one.
		else if (const FObjectPropertyBase* Object = CastField<FObjectPropertyBase>(Property))
		{
			Out.set_bool(IsValid(Object->GetObjectPropertyValue(Value)));
		}
		else if (Property->IsA<FStructProperty>())
		{
			Out.set_bool(true);
		}
		else
		{
			Out.clear();
		}
	}

	virtual bool write(ruin::Place Place, const ruin::Value& Value) override
	{
		const FProperty* Property = static_cast<const FProperty*>(Place.member);
		// Made apart, so that a value it can't be leaves the object as it was.
		const FScratch Now(Property);
		if (!Set(Property, Now.At, Value)) { return false; }
		// Through its Setter, if it has one.
		if (Property->HasSetter()) { Property->CallSetter(Place.in, Now.At); }
		else { Property->CopyCompleteValue(AtOf(Property, Place.in), Now.At); }
		return true;
	}

	virtual ruin::Object record(ruin::Place Place) override
	{
		if (Maps.Contains(Place.member)) { return { Place.member, Place.in, false }; }
		const FProperty* Property = nullptr;
		void* Value = Find(Place, Property);
		if (!Value) { return {}; }
		if (const FStructProperty* Struct = CastField<FStructProperty>(Property)) { return { Struct->Struct.Get(), Value, false }; }
		if (const FObjectPropertyBase* Pointer = CastField<FObjectPropertyBase>(Property))
		{
			UObject* Object = Pointer->GetObjectPropertyValue(Value);
			return IsValid(Object) ? ruin::Object{ AsType(Object->GetClass()), Object, true } : ruin::Object{ nullptr, nullptr, true };
		}
		return {};
	}

	virtual ruin::Holds rows_hold(const ruin::Member& List) override
	{
		const FProperty* Property = Unwrapped(static_cast<const FProperty*>(List.member));
		if (const FArrayProperty* Array = CastField<FArrayProperty>(Property)) { return HoldsOf(Array->Inner); }
		if (const FSetProperty* Of = CastField<FSetProperty>(Property)) { return HoldsOf(Of->ElementProp); }
		return ruin::Holds::Record;
	}

	virtual bool can_set_rows(const ruin::Member& List) override
	{
		return !Unwrapped(static_cast<const FProperty*>(List.member))->IsA<FSetProperty>();
	}

	virtual size_t count(ruin::Place List) override
	{
		const FProperty* Property = nullptr;
		void* Value = Find(List, Property);
		if (!Value) { return 0; }
		if (const FArrayProperty* Array = CastField<FArrayProperty>(Property)) { return (size_t)FScriptArrayHelper(Array, Value).Num(); }
		// Their entries have gaps between them.
		TArray<void*>& Rows = Sparse.FindOrAdd(Value);
		Rows.Reset();
		if (const FMapProperty* Map = CastField<FMapProperty>(Property))
		{
			Maps.Add(Map, Map);
			FScriptMapHelper Helper(Map, Value);
			for (int32 I = 0; I < Helper.GetMaxIndex(); ++I)
			{
				if (Helper.IsValidIndex(I)) { Rows.Add(Helper.GetPairPtr(I)); }
			}
		}
		else if (const FSetProperty* Of = CastField<FSetProperty>(Property))
		{
			FScriptSetHelper Helper(Of, Value);
			for (int32 I = 0; I < Helper.GetMaxIndex(); ++I)
			{
				if (Helper.IsValidIndex(I)) { Rows.Add(Helper.GetElementPtr(I)); }
			}
		}
		return (size_t)Rows.Num();
	}

	virtual ruin::Place row(ruin::Place List, size_t Row) override
	{
		const FProperty* Property = nullptr;
		void* Value = Find(List, Property);
		if (const FArrayProperty* Array = CastField<FArrayProperty>(Property))
		{
			return { Array->Inner, FScriptArrayHelper(Array, Value).GetRawPtr((int32)Row) };
		}
		void* At = Sparse.FindChecked(Value)[(int32)Row];
		if (const FSetProperty* Of = CastField<FSetProperty>(Property)) { return { Of->ElementProp, At }; }
		return { Property, At };
	}

	virtual bool call(const ruin::Method& Method, void* Object, const std::vector<ruin::Argument>& Arguments, ruin::Value& Answer,
		std::string& Wrong) override
	{
		UFunction* Function = AsFunction(Method.method);
		TArray<FProperty*> Takes;
		const FProperty* Gives = Signature(Function, Takes);
		const FCall Call(Function);
		for (int32 I = 0; I < Takes.Num(); ++I)
		{
			if (!Give(Takes[I], AtOf(Takes[I], Call.Memory), Arguments[(size_t)I], Method, Wrong)) { return false; }
		}
		static_cast<UObject*>(Object)->ProcessEvent(Function, Call.Memory);
		if (Gives) { read({ Gives, Call.Memory }, Answer); }
		return true;
	}

private:
	/** A call's arguments and answer. */
	struct FCall
	{
		explicit FCall(const UFunction* InFunction)
			: Function(InFunction)
			, Memory(static_cast<uint8*>(FMemory::MallocZeroed(FMath::Max<int32>(InFunction->ParmsSize, 1), FMath::Max(InFunction->GetMinAlignment(), 16))))
		{
			for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It) { It->InitializeValue_InContainer(Memory); }
		}
		~FCall()
		{
			for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It) { It->DestroyValue_InContainer(Memory); }
			FMemory::Free(Memory);
		}
		UE_NONCOPYABLE(FCall);

		const UFunction* Function;
		uint8* Memory;
	};

	/** A value of a property's type, of its own. */
	struct FScratch
	{
		explicit FScratch(const FProperty* InProperty)
			: Property(InProperty), At(FMemory::MallocZeroed(FMath::Max(InProperty->GetSize(), 1), FMath::Max(InProperty->GetMinAlignment(), 16)))
		{
			Property->InitializeValue(At);
		}
		~FScratch()
		{
			Property->DestroyValue(At);
			FMemory::Free(At);
		}
		UE_NONCOPYABLE(FScratch);

		const FProperty* Property;
		void* At;
	};

	static const UStruct* AsStruct(const void* Type) { return static_cast<const UStruct*>(Type); }
	/** As AsStruct takes it back. */
	static const void* AsType(const UStruct* Type) { return Type; }
	static UFunction* AsFunction(const void* Method) { return const_cast<UFunction*>(static_cast<const UFunction*>(Method)); }
	static void* AtOf(const FProperty* Property, void* In) { return static_cast<uint8*>(In) + Property->GetOffset_ForInternal(); }

	/** A Blueprint's names may have spaces, which markup's can't. */
	static std::string Text(const FString& From)
	{
		return std::string(TCHAR_TO_UTF8(*From.Replace(TEXT(" "), TEXT(""))));
	}

	/** A struct made in the editor calls its member Price Price_5_0123456789ABCDEF0123456789ABCDEF, and a packaged game knows no other. */
	static std::string NameOf(const FProperty* Property)
	{
		FString Name = Property->GetAuthoredName();
		int32 Id = INDEX_NONE;
		if (Name.FindLastChar(TEXT('_'), Id) && Name.Len() - Id == 33)
		{
			int32 Number = Id - 1;
			while (Number > 0 && FChar::IsDigit(Name[Number])) { --Number; }
			bool bId = Number > 0 && Number < Id - 1 && Name[Number] == TEXT('_');
			for (int32 I = Id + 1; I < Name.Len(); ++I) { bId &= FChar::IsHexDigit(Name[I]); }
			if (bId) { Name.LeftInline(Number); }
		}
		return Text(Name);
	}

	static std::string NameOf(const UStruct* Type)
	{
		const UClass* Class = Cast<UClass>(Type);
		if (Class && !Class->HasAnyClassFlags(CLASS_Native))
		{
			FString Name = Class->GetName();
			Name.RemoveFromEnd(TEXT("_C"));
			return Text(Name);
		}
		return Text(FString(Type->GetPrefixCPP()) + Type->GetName());
	}

	/** A type as its class writes it. */
	static std::string TypeName(const FProperty* Property)
	{
		FString More;
		const FString Type = Property->GetCPPType(&More);
		return std::string(TCHAR_TO_UTF8(*(Type + More)));
	}

	static void SetText(ruin::Value& Out, const FString& From)
	{
		const FTCHARToUTF8 Text(*From, From.Len());
		Out.set_text(reinterpret_cast<const char*>(Text.Get()), (size_t)Text.Length());
	}

	/** What a function is given, and its answer: what it returns, or a Blueprint's one output. */
	static const FProperty* Signature(const UFunction* Function, TArray<FProperty*>& Takes)
	{
		const FProperty* Gives = Function->GetReturnProperty();
		int32 Outputs = 0;
		for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
		{
			if (It->HasAnyPropertyFlags(CPF_ReturnParm)) { continue; }
			// A reference is given too, const or not.
			if (!It->HasAnyPropertyFlags(CPF_OutParm) || It->HasAnyPropertyFlags(CPF_ReferenceParm | CPF_ConstParm))
			{
				Takes.Add(*It);
				continue;
			}
			++Outputs;
			if (!Function->GetReturnProperty()) { Gives = Outputs == 1 ? *It : nullptr; }
		}
		return Gives;
	}

	static const UEnum* EnumOf(const FProperty* Property)
	{
		if (const FEnumProperty* Enum = CastField<FEnumProperty>(Property)) { return Enum->GetEnum(); }
		const FNumericProperty* Number = CastField<FNumericProperty>(Property);
		return Number ? Number->GetIntPropertyEnum() : nullptr;
	}

	static const FNumericProperty* NumberOf(const FProperty* Property)
	{
		const FEnumProperty* Enum = CastField<FEnumProperty>(Property);
		return Enum ? Enum->GetUnderlyingProperty() : CastField<FNumericProperty>(Property);
	}

	/** What an optional's is when it has one. */
	static const FProperty* Unwrapped(const FProperty* Property)
	{
		while (const FOptionalProperty* Optional = CastField<FOptionalProperty>(Property)) { Property = Optional->GetValueProperty(); }
		return Property;
	}

	static ruin::Holds HoldsOf(const FProperty* Property)
	{
		Property = Unwrapped(Property);
		if (Property->ArrayDim > 1 || Property->IsA<FClassProperty>()) { return ruin::Holds::Other; }
		if (Property->IsA<FArrayProperty>() || Property->IsA<FMapProperty>() || Property->IsA<FSetProperty>()) { return ruin::Holds::List; }
		if (Property->IsA<FSoftObjectProperty>()) { return ruin::Holds::Value; }
		if (Property->IsA<FStructProperty>() || Property->IsA<FObjectPropertyBase>()) { return ruin::Holds::Record; }
		const bool bValue = Property->IsA<FBoolProperty>() || Property->IsA<FNumericProperty>() || Property->IsA<FEnumProperty>()
			|| Property->IsA<FStrProperty>() || Property->IsA<FNameProperty>() || Property->IsA<FTextProperty>();
		return bValue ? ruin::Holds::Value : ruin::Holds::Other;
	}

	static ruin::Member MemberOf(const std::string& Name, const FProperty* Property)
	{
		ruin::Member Member;
		Member.name = Name;
		Member.member = Property;
		Member.holds = HoldsOf(Property);
		Member.is_bool = Property->IsA<FBoolProperty>();
		Member.can_set = !Property->HasGetter() || Property->HasSetter();
		return Member;
	}

	/** Where a place's value is, and of what type, or null for an optional with none. */
	void* Find(ruin::Place Place, const FProperty*& Property)
	{
		Property = static_cast<const FProperty*>(Place.member);
		if (!Property || !Place.in) { return nullptr; }
		void* Value = nullptr;
		if (Property->HasGetter())
		{
			TUniquePtr<FScratch>& Got = Gotten.FindOrAdd(Property);
			if (!Got) { Got = MakeUnique<FScratch>(Property); }
			Property->CallGetter(Place.in, Got->At);
			Value = Got->At;
		}
		else
		{
			Value = AtOf(Property, Place.in);
		}
		while (const FOptionalProperty* Optional = CastField<FOptionalProperty>(Property))
		{
			Value = Optional->GetValuePointerForReadOrReplaceIfSet(Value);
			if (!Value) { return nullptr; }
			Property = Optional->GetValueProperty();
		}
		return Value;
	}

	template <typename PropertyType>
	static bool SetNumber(const FProperty* Property, void* At, const ruin::Value& Value, bool& bSet)
	{
		const PropertyType* Number = CastField<PropertyType>(Property);
		if (!Number) { return false; }
		typename PropertyType::TCppType Now{};
		bSet = Value.to(Now);
		if (bSet) { Number->SetPropertyValue(At, Now); }
		return true;
	}

	/** Sets a plain value, or returns false where it's none of the property's. */
	static bool Set(const FProperty* Property, void* At, const ruin::Value& Value)
	{
		if (const FOptionalProperty* Optional = CastField<FOptionalProperty>(Property))
		{
			const FScratch Inner(Optional->GetValueProperty());
			if (!Set(Inner.Property, Inner.At, Value)) { return false; }
			Inner.Property->CopyCompleteValue(Optional->MarkSetAndGetInitializedValuePointerToReplace(At), Inner.At);
			return true;
		}
		if (const FBoolProperty* Bool = CastField<FBoolProperty>(Property))
		{
			Bool->SetPropertyValue(At, Value.is_true());
			return true;
		}
		if (const UEnum* Enum = EnumOf(Property))
		{
			const int64 Number = Enum->GetValueByNameString(UTF8_TO_TCHAR(Value.to_text().c_str()));
			if (Number == INDEX_NONE) { return false; }
			NumberOf(Property)->SetIntPropertyValue(At, Number);
			return true;
		}
		bool bSet = false;
		if (SetNumber<FIntProperty>(Property, At, Value, bSet) || SetNumber<FFloatProperty>(Property, At, Value, bSet)
			|| SetNumber<FDoubleProperty>(Property, At, Value, bSet) || SetNumber<FByteProperty>(Property, At, Value, bSet)
			|| SetNumber<FInt64Property>(Property, At, Value, bSet) || SetNumber<FUInt32Property>(Property, At, Value, bSet)
			|| SetNumber<FInt8Property>(Property, At, Value, bSet) || SetNumber<FInt16Property>(Property, At, Value, bSet)
			|| SetNumber<FUInt16Property>(Property, At, Value, bSet) || SetNumber<FUInt64Property>(Property, At, Value, bSet))
		{
			return bSet;
		}
		const FString Now(UTF8_TO_TCHAR(Value.to_text().c_str()));
		if (const FStrProperty* String = CastField<FStrProperty>(Property)) { String->SetPropertyValue(At, Now); }
		else if (const FNameProperty* Name = CastField<FNameProperty>(Property)) { Name->SetPropertyValue(At, FName(*Now)); }
		else if (const FTextProperty* Localized = CastField<FTextProperty>(Property)) { Localized->SetPropertyValue(At, FText::FromString(Now)); }
		else if (const FSoftObjectProperty* Soft = CastField<FSoftObjectProperty>(Property)) { Soft->SetPropertyValue(At, FSoftObjectPtr(FSoftObjectPath(Now))); }
		else { return false; }
		return true;
	}

	/** Puts what the page gives into a call. */
	bool Give(const FProperty* Takes, void* At, const ruin::Argument& Given, const ruin::Method& Method, std::string& Wrong)
	{
		if (const FOptionalProperty* Optional = CastField<FOptionalProperty>(Takes); Optional && Given.is_record)
		{
			const FScratch Inner(Optional->GetValueProperty());
			if (!Give(Inner.Property, Inner.At, Given, Method, Wrong)) { return false; }
			Inner.Property->CopyCompleteValue(Optional->MarkSetAndGetInitializedValuePointerToReplace(At), Inner.At);
			return true;
		}
		const ruin::Object Item = Given.is_record ? record(Given.place) : ruin::Object();
		const FObjectPropertyBase* Pointer = CastField<FObjectPropertyBase>(Takes);
		if (const FStructProperty* Struct = CastField<FStructProperty>(Takes))
		{
			if (Item.at && !Item.stays && !Maps.Contains(Item.type) && AsStruct(Item.type)->IsChildOf(Struct->Struct))
			{
				if (Takes->HasAnyPropertyFlags(CPF_ReferenceParm) && !Takes->HasAnyPropertyFlags(CPF_ConstParm))
				{
					Wrong = Method.written + " is given a copy, so what it changes would be lost. Take " + NameOf(Struct->Struct)
						+ " by value, or name the item's row, {{for item, row in items}}, and give it that";
					return false;
				}
				Struct->Struct->CopyScriptStruct(At, Item.at);
				return true;
			}
		}
		else if (Pointer && !Takes->IsA<FSoftObjectProperty>())
		{
			const bool bNone = Given.is_record ? !Item.at : Given.value.kind == ruin::Value::Kind::Nothing;
			if (bNone || (Item.at && Item.stays && AsStruct(Item.type)->IsChildOf(Pointer->PropertyClass)))
			{
				Pointer->SetObjectPropertyValue(At, static_cast<UObject*>(Item.at));
				return true;
			}
		}
		else if (!Given.is_record && Set(Takes, At, Given.value))
		{
			return true;
		}
		Wrong = ruin::wrong_argument(*this, Given, Method, TypeName(Takes), Takes->IsA<FNumericProperty>());
		return false;
	}

	/** Its class is a Blueprint's, which has no C++ to add a line to. */
	bool bBlueprint = false;
	TMap<const void*, const FMapProperty*> Maps;
	/** The rows of a map or a set, as they were last counted. */
	TMap<const void*, TArray<void*>> Sparse;
	TMap<const UFunction*, TUniquePtr<FCall>> Answers;
	TMap<const FProperty*, TUniquePtr<FScratch>> Gotten;
};
