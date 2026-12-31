#include "SwarmMaker.h"

#include "EdGraph/EdGraph.h"
#include "EdGraph/EdGraphPin.h"
#include "EdGraphSchema_Niagara.h"
#include "Materials/MaterialInterface.h"
#include "Modules/ModuleManager.h"
#include "NiagaraDataInterfaceTexture.h"
#include "NiagaraEmitter.h"
#include "NiagaraEmitterHandle.h"
#include "NiagaraExternalSystemEditorUtilities.h"
#include "NiagaraGraph.h"
#include "NiagaraNodeCustomHlsl.h"
#include "NiagaraScript.h"
#include "NiagaraScriptSource.h"
#include "NiagaraSpriteRendererProperties.h"
#include "NiagaraSystem.h"

IMPLEMENT_MODULE(FDefaultModuleImpl, FirefliesEditor);

using FType = FNiagaraTypeDefinition;
using FEdit = UNiagaraExternalEditUtilities;

namespace
{
	/** A value the code reads or writes, under Name, and the parameter it is. */
	struct FWire
	{
		const TCHAR* Name;
		const TCHAR* Parameter;
		FType Type;
	};

	FType Picture()
	{
		return FType(UNiagaraDataInterfaceTexture::StaticClass());
	}

	/** What the game sets: a user parameter of the system, and an input of the module with the same name. */
	struct FKnob
	{
		const TCHAR* Name;
		FType Type;
		TArray<float> Value;
	};

	TArray<FKnob> Knobs()
	{
		const FType Vector = FType::GetVec3Def(), Four = FType::GetVec4Def(), Number = FType::GetFloatDef();
		return {
			{TEXT("Homes"), Picture(), {}},
			{TEXT("Shapes"), Picture(), {}},
			{TEXT("Origin"), Vector, {0, 0, 150}},
			{TEXT("AxisX"), Vector, {0, 240, 0}},
			{TEXT("AxisY"), Vector, {0, 0, 135}},
			{TEXT("Gather"), Number, {1}},
			{TEXT("Restless"), Number, {1}},
			{TEXT("Roamers"), Number, {0.08f}},
			{TEXT("Size"), Number, {1}},
			{TEXT("Glow"), Number, {6}},
			{TEXT("Pointer"), Four, {0, 0, 0, 0}},
			{TEXT("Pulse"), Four, {0, 0, 0, 100}},
			{TEXT("Meadow"), Vector, {0, 0, 90}},
			{TEXT("MeadowSize"), Vector, {900, 1400, 160}},
		};
	}

	TArray<FWire> Reads()
	{
		TArray<FWire> All = {
			{TEXT("Position"), TEXT("Particles.Position"), FType::GetPositionDef()},
			{TEXT("Velocity"), TEXT("Particles.Velocity"), FType::GetVec3Def()},
			{TEXT("Perch"), TEXT("Particles.Perch"), FType::GetVec4Def()},
			{TEXT("UniqueID"), TEXT("Particles.UniqueID"), FType::GetIntDef()},
			{TEXT("DeltaTime"), TEXT("Engine.DeltaTime"), FType::GetFloatDef()},
			{TEXT("Time"), TEXT("Engine.Time"), FType::GetFloatDef()},
		};
		for (const FKnob& Knob : Knobs())
		{
			All.Add({Knob.Name, nullptr, Knob.Type});
		}
		return All;
	}

	TArray<FWire> Writes()
	{
		return {
			{TEXT("OutPosition"), TEXT("Particles.Position"), FType::GetPositionDef()},
			{TEXT("OutVelocity"), TEXT("Particles.Velocity"), FType::GetVec3Def()},
			{TEXT("OutPerch"), TEXT("Particles.Perch"), FType::GetVec4Def()},
			{TEXT("OutColor"), TEXT("Particles.Color"), FType::GetColorDef()},
			{TEXT("OutSize"), TEXT("Particles.SpriteSize"), FType::GetVec2Def()},
			{TEXT("OutTurn"), TEXT("Particles.SpriteRotation"), FType::GetFloatDef()},
			{TEXT("OutLook"), TEXT("Particles.DynamicMaterialParameter"), FType::GetVec4Def()},
		};
	}

	UEdGraphNode* FindNode(UEdGraph& Graph, const TCHAR* Class)
	{
		for (UEdGraphNode* Node : Graph.Nodes)
		{
			if (Node && Node->GetClass()->GetName() == Class)
			{
				return Node;
			}
		}
		return nullptr;
	}

	/** Connects Pin to Node's "add a pin" pin, which becomes a pin for the parameter Name. */
	FString Wire(UNiagaraNode& Node, UEdGraphPin& Pin, const FString& Name)
	{
		const EEdGraphPinDirection Side = Pin.Direction == EGPD_Input ? EGPD_Output : EGPD_Input;
		UEdGraphPin* Add = nullptr;
		for (UEdGraphPin* Each : Node.Pins)
		{
			if (Each->Direction == Side && Each->PinType.PinSubCategory == TEXT("DynamicAddPin"))
			{
				Add = Each;
			}
		}
		if (!Add)
		{
			return TEXT("no pin to add with for ") + Name;
		}
		if (!GetDefault<UEdGraphSchema_Niagara>()->TryCreateConnection(Add, &Pin) || Pin.LinkedTo.Num() != 1)
		{
			return TEXT("can't connect ") + Name;
		}
		UEdGraphPin* Made = Pin.LinkedTo[0];
		Node.CommitEditablePinName(FText::FromString(Name), Made, true);
		return Made->PinName.ToString() == Name ? FString() : FString::Printf(TEXT("%s became %s"), *Name, *Made->PinName.ToString());
	}
}

FString USwarmMaker::WriteModule(UNiagaraScript* Module, const FString& Code)
{
	UNiagaraScriptSource* Source = Module ? Cast<UNiagaraScriptSource>(Module->GetLatestSource()) : nullptr;
	if (!Source || !Source->NodeGraph)
	{
		return TEXT("no graph to write in");
	}
	UEdGraph& Graph = *Source->NodeGraph;
	UNiagaraNode* Get = Cast<UNiagaraNode>(FindNode(Graph, TEXT("NiagaraNodeParameterMapGet")));
	UNiagaraNode* Set = Cast<UNiagaraNode>(FindNode(Graph, TEXT("NiagaraNodeParameterMapSet")));
	if (!Get || !Set)
	{
		return TEXT("Niagara's empty module isn't as it was");
	}

	UNiagaraNodeCustomHlsl* Node = NewObject<UNiagaraNodeCustomHlsl>(&Graph, NAME_None, RF_Transactional);
	Node->Signature.Name = TEXT("Swarm");
	Node->ScriptUsage = ENiagaraScriptUsage::Module;
	for (const FWire& In : Reads())
	{
		Node->Signature.Inputs.Add(FNiagaraVariable(In.Type, In.Name));
	}
	for (const FWire& Out : Writes())
	{
		Node->Signature.Outputs.Add(FNiagaraVariable(Out.Type, Out.Name));
	}
	FStrProperty* Text = FindFProperty<FStrProperty>(UNiagaraNodeCustomHlsl::StaticClass(), TEXT("CustomHlsl"));
	if (!Text)
	{
		return TEXT("Custom HLSL nodes have no CustomHlsl");
	}
	Text->SetPropertyValue_InContainer(Node, Code);
	Graph.AddNode(Node, false, false);
	Node->CreateNewGuid();
	Node->PostPlacedNewNode();
	Node->AllocateDefaultPins();
	Node->NodePosX = -150;
	Node->NodePosY = 60;
	Get->NodePosX = -600;
	Get->NodePosY = 60;
	Set->NodePosX = 350;

	FString Problems;
	const auto Connect = [&](const TArray<FWire>& All, EEdGraphPinDirection Side, UNiagaraNode& Other)
	{
		for (const FWire& Each : All)
		{
			UEdGraphPin* Pin = Node->FindPin(FName(Each.Name), Side);
			const FString Name = Each.Parameter ? FString(Each.Parameter) : FString(TEXT("Module.")) + Each.Name;
			const FString Problem = Pin ? Wire(Other, *Pin, Name) : FString(TEXT("no pin ")) + Each.Name;
			Problems += Problem.IsEmpty() ? Problem : Problem + LINE_TERMINATOR;
		}
	};
	Connect(Reads(), EGPD_Input, *Get);
	Connect(Writes(), EGPD_Output, *Set);
	Graph.NotifyGraphChanged();
	Module->RequestCompile(FGuid());
	Module->MarkPackageDirty();
	return Problems;
}

UNiagaraSystem* USwarmMaker::MakeSystem(const FString& Name, const FString& Folder, UNiagaraScript* Module, UMaterialInterface* Material, FString& OutProblems)
{
	FNiagaraExternalEditContext Start;
	UNiagaraSystem* System = FEdit::CreateNiagaraSystem(Name, Folder, nullptr, Start);
	if (!System)
	{
		OutProblems = Start.HasErrors() ? Start.Errors[0].ToString() : TEXT("no system");
		return nullptr;
	}
	FNiagaraExternalEditContext Edit(System);
	const auto Value = [](const FKnob& Knob)
	{
		FNiagaraExt_VariableValue Made;
		if (Knob.Value.IsEmpty())
		{
			Made.Set(Knob.Type, FNiagaraVariant(NewObject<UNiagaraDataInterfaceTexture>(GetTransientPackage())));
		}
		else
		{
			Made.Set(Knob.Type, FNiagaraVariant(Knob.Value.GetData(), Knob.Value.Num() * sizeof(float)));
		}
		return Made;
	};
	const auto User = [&](const TCHAR* Each, const FType& Type, const FNiagaraExt_VariableValue& Default)
	{
		FNiagaraExt_UserVariable Made;
		Made.Name = FName(FString(TEXT("User.")) + Each);
		Made.Type = Type;
		Made.DefaultValue = Default;
		FEdit::AddUserVariable(System, Made, Edit);
	};
	for (const FKnob& Knob : Knobs())
	{
		User(Knob.Name, Knob.Type, Value(Knob));
	}
	const int32 Many = 40000;
	FNiagaraExt_VariableValue Count;
	Count.Set(FType::GetIntDef(), FNiagaraVariant(&Many, sizeof(Many)));
	User(TEXT("Fireflies"), FType::GetIntDef(), Count);

	const FName Emitter = TEXT("Fireflies");
	FNiagaraExt_EmitterTopology Built;
	FEdit::AddEmitter(LoadObject<UNiagaraEmitter>(nullptr, TEXT("/Niagara/DefaultAssets/Templates/Emitters/Minimal.Minimal")), Emitter, Built, Edit);
	FVersionedNiagaraEmitterData* Data = System->GetEmitterHandles().Num() ? System->GetEmitterHandles()[0].GetEmitterData() : nullptr;
	if (!Data)
	{
		OutProblems = TEXT("no emitter");
		return System;
	}
	Data->SimTarget = ENiagaraSimTarget::GPUComputeSim;
	Data->CalculateBoundsMode = ENiagaraEmitterCalculateBoundMode::Fixed;
	Data->FixedBounds = FBox(FVector(-3000), FVector(3000));

	const auto Place = [&](const TCHAR* Script, FName Item = NAME_None, FName Input = NAME_None)
	{
		FNiagaraExt_StackItemReference Made(System, Built.EmitterName, Script, Item);
		if (!Input.IsNone())
		{
			Made.InputNameStack.Add(Input);
		}
		return Made;
	};
	const auto Link = [&](const FNiagaraExt_StackItemReference& Input, const FString& To, const FType& Type)
	{
		// The struct's own type isn't exported, so it's found by name.
		FNiagaraExt_StackInputData_Linked Linked;
		Linked.LinkedVariable.Name = FName(To);
		Linked.LinkedVariable.Type = Type;
		FNiagaraExt_StackInputValue Set;
		Set.InitializeAs(FindObjectChecked<UScriptStruct>(nullptr, TEXT("/Script/NiagaraEditor.NiagaraExt_StackInputData_Linked")), reinterpret_cast<const uint8*>(&Linked));
		FEdit::SetStackInputData(Input, Set, Edit);
	};
	const auto Say = [&](const FNiagaraExt_ModuleTopology& Of)
	{
		for (const FNiagaraExt_StackInputTopology& Input : Of.Inputs)
		{
			UE_LOG(LogTemp, Display, TEXT("Swarm: %s has %s (%s)%s"), *Of.ModuleName.ToString(), *Input.Name.ToString(), *Input.Type.GetName(), Input.bIsVisible ? TEXT("") : TEXT(", hidden"));
		}
	};

	// Everyone is there from the first frame, and nobody dies.
	for (const FNiagaraExt_ModuleTopology& Each : Built.EmitterUpdateScript.Modules)
	{
		Say(Each);
	}
	FNiagaraExt_ModuleTopology Burst;
	FEdit::AddModule(Place(TEXT("EmitterUpdateScript")), LoadObject<UNiagaraScript>(nullptr, TEXT("/Niagara/Modules/Emitter/SpawnBurst_Instantaneous.SpawnBurst_Instantaneous")), Burst, Edit);
	Say(Burst);
	Link(Place(TEXT("EmitterUpdateScript"), Burst.ModuleName, TEXT("Spawn Count")), TEXT("User.Fireflies"), FType::GetIntDef());
	// The system's loops go on, and only the first one makes any.
	FNiagaraBool Yes;
	Yes.SetValue(true);
	FNiagaraInt32 One;
	One.Value = 1;
	const auto Set = [&](const TCHAR* Input, const UScriptStruct* Type, const void* Value)
	{
		FNiagaraExt_StackInputValue Made;
		Made.InitializeAs(Type, static_cast<const uint8*>(Value));
		FEdit::SetStackInputData(Place(TEXT("EmitterUpdateScript"), Burst.ModuleName, Input), Made, Edit);
	};
	Set(TEXT("UseLoopCountLimit"), FNiagaraBool::StaticStruct(), &Yes);
	Set(TEXT("Loop Count Limit"), FNiagaraInt32::StaticStruct(), &One);
	FEdit::RemoveModule(Place(TEXT("ParticleUpdateScript"), TEXT("ParticleState")), Edit);

	FNiagaraExt_SetParameterEntry Perch;
	Perch.Variable.Name = TEXT("Particles.Perch");
	Perch.Variable.Type = FType::GetVec4Def();
	const FVector4f New(0.5f, 0.5f, 0, -1);
	Perch.DefaultValue.Set(FType::GetVec4Def(), FNiagaraVariant(&New, sizeof(New)));
	FNiagaraExt_ModuleTopology Spawned;
	FEdit::AddSetParametersModule(Place(TEXT("ParticleSpawnScript")), {Perch}, Spawned, Edit);

	FNiagaraExt_ModuleTopology Swarm;
	FEdit::AddModule(Place(TEXT("ParticleUpdateScript")), Module, Swarm, Edit);
	Say(Swarm);
	for (const FKnob& Knob : Knobs())
	{
		Link(Place(TEXT("ParticleUpdateScript"), Swarm.ModuleName, Knob.Name), FString(TEXT("User.")) + Knob.Name, Knob.Type);
	}

	Data = System->GetEmitterHandles()[0].GetEmitterData();
	bool bDrawn = false;
	for (UNiagaraRendererProperties* Each : Data->GetRenderers())
	{
		if (UNiagaraSpriteRendererProperties* Sprites = Cast<UNiagaraSpriteRendererProperties>(Each))
		{
			Sprites->Material = Material;
			Sprites->SortMode = ENiagaraSortMode::None;
			bDrawn = true;
		}
	}
	if (!bDrawn)
	{
		Edit.Error(FText::FromString(TEXT("the emitter has no sprites")));
	}

	System->RequestCompile(true);
	System->WaitForCompilationComplete(true, false);
	FNiagaraExt_SystemCompileState State;
	FNiagaraExternalEditContext After(System);
	FEdit::GetSystemCompileState(System, State, After);
	for (const FNiagaraExt_ScriptCompileInfo& Script : State.Scripts)
	{
		if (!Script.ErrorSummary.IsEmpty())
		{
			OutProblems += Script.ScriptName.ToString() + TEXT(": ") + Script.ErrorSummary + LINE_TERMINATOR;
		}
		for (const FNiagaraExt_CompileEvent& Event : Script.CompileEvents)
		{
			if (Event.Severity == ENiagaraExt_CompileEventSeverity::Error || Event.Severity == ENiagaraExt_CompileEventSeverity::Warning)
			{
				OutProblems += Script.ScriptName.ToString() + TEXT(": ") + Event.Message + LINE_TERMINATOR;
			}
		}
	}
	for (const FText& Each : Edit.Errors)
	{
		OutProblems += Each.ToString() + LINE_TERMINATOR;
	}
	System->MarkPackageDirty();
	return System;
}
