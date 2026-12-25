# JitPendingRequestResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequestId** | Pointer to **string** |  | [optional] 
**AgentId** | Pointer to **string** |  | [optional] 
**AgentName** | Pointer to **string** |  | [optional] 
**Agent** | Pointer to **map[string]interface{}** |  | [optional] 
**TaskId** | Pointer to **string** |  | [optional] 
**AuthorizationDetails** | Pointer to **map[string]interface{}** |  | [optional] 
**Justification** | Pointer to **NullableString** |  | [optional] 
**RiskLevel** | Pointer to **string** |  | [optional] 
**OnBehalfOf** | Pointer to **NullableString** |  | [optional] 
**DelegationConsentRequired** | Pointer to **bool** |  | [optional] 
**YourConsentRequired** | Pointer to **bool** |  | [optional] 
**CanDecide** | Pointer to **bool** | Whether an approve or deny by the caller would be accepted now. | [optional] 
**Reason** | Pointer to **NullableString** | Why the caller cannot decide the request; null when &#x60;can_decide&#x60; is true. | [optional] 
**ReasonDescription** | Pointer to **NullableString** |  | [optional] 
**RequestedTtl** | Pointer to **int32** |  | [optional] 
**CreatedAt** | Pointer to **time.Time** |  | [optional] 
**ExpiresAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewJitPendingRequestResponse

`func NewJitPendingRequestResponse() *JitPendingRequestResponse`

NewJitPendingRequestResponse instantiates a new JitPendingRequestResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewJitPendingRequestResponseWithDefaults

`func NewJitPendingRequestResponseWithDefaults() *JitPendingRequestResponse`

NewJitPendingRequestResponseWithDefaults instantiates a new JitPendingRequestResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRequestId

`func (o *JitPendingRequestResponse) GetRequestId() string`

GetRequestId returns the RequestId field if non-nil, zero value otherwise.

### GetRequestIdOk

`func (o *JitPendingRequestResponse) GetRequestIdOk() (*string, bool)`

GetRequestIdOk returns a tuple with the RequestId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequestId

`func (o *JitPendingRequestResponse) SetRequestId(v string)`

SetRequestId sets RequestId field to given value.

### HasRequestId

`func (o *JitPendingRequestResponse) HasRequestId() bool`

HasRequestId returns a boolean if a field has been set.

### GetAgentId

`func (o *JitPendingRequestResponse) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *JitPendingRequestResponse) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *JitPendingRequestResponse) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *JitPendingRequestResponse) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### GetAgentName

`func (o *JitPendingRequestResponse) GetAgentName() string`

GetAgentName returns the AgentName field if non-nil, zero value otherwise.

### GetAgentNameOk

`func (o *JitPendingRequestResponse) GetAgentNameOk() (*string, bool)`

GetAgentNameOk returns a tuple with the AgentName field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentName

`func (o *JitPendingRequestResponse) SetAgentName(v string)`

SetAgentName sets AgentName field to given value.

### HasAgentName

`func (o *JitPendingRequestResponse) HasAgentName() bool`

HasAgentName returns a boolean if a field has been set.

### GetAgent

`func (o *JitPendingRequestResponse) GetAgent() map[string]interface{}`

GetAgent returns the Agent field if non-nil, zero value otherwise.

### GetAgentOk

`func (o *JitPendingRequestResponse) GetAgentOk() (*map[string]interface{}, bool)`

GetAgentOk returns a tuple with the Agent field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgent

`func (o *JitPendingRequestResponse) SetAgent(v map[string]interface{})`

SetAgent sets Agent field to given value.

### HasAgent

`func (o *JitPendingRequestResponse) HasAgent() bool`

HasAgent returns a boolean if a field has been set.

### GetTaskId

`func (o *JitPendingRequestResponse) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *JitPendingRequestResponse) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *JitPendingRequestResponse) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *JitPendingRequestResponse) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### GetAuthorizationDetails

`func (o *JitPendingRequestResponse) GetAuthorizationDetails() map[string]interface{}`

GetAuthorizationDetails returns the AuthorizationDetails field if non-nil, zero value otherwise.

### GetAuthorizationDetailsOk

`func (o *JitPendingRequestResponse) GetAuthorizationDetailsOk() (*map[string]interface{}, bool)`

GetAuthorizationDetailsOk returns a tuple with the AuthorizationDetails field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuthorizationDetails

`func (o *JitPendingRequestResponse) SetAuthorizationDetails(v map[string]interface{})`

SetAuthorizationDetails sets AuthorizationDetails field to given value.

### HasAuthorizationDetails

`func (o *JitPendingRequestResponse) HasAuthorizationDetails() bool`

HasAuthorizationDetails returns a boolean if a field has been set.

### GetJustification

`func (o *JitPendingRequestResponse) GetJustification() string`

GetJustification returns the Justification field if non-nil, zero value otherwise.

### GetJustificationOk

`func (o *JitPendingRequestResponse) GetJustificationOk() (*string, bool)`

GetJustificationOk returns a tuple with the Justification field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJustification

`func (o *JitPendingRequestResponse) SetJustification(v string)`

SetJustification sets Justification field to given value.

### HasJustification

`func (o *JitPendingRequestResponse) HasJustification() bool`

HasJustification returns a boolean if a field has been set.

### SetJustificationNil

`func (o *JitPendingRequestResponse) SetJustificationNil(b bool)`

 SetJustificationNil sets the value for Justification to be an explicit nil

### UnsetJustification
`func (o *JitPendingRequestResponse) UnsetJustification()`

UnsetJustification ensures that no value is present for Justification, not even an explicit nil
### GetRiskLevel

`func (o *JitPendingRequestResponse) GetRiskLevel() string`

GetRiskLevel returns the RiskLevel field if non-nil, zero value otherwise.

### GetRiskLevelOk

`func (o *JitPendingRequestResponse) GetRiskLevelOk() (*string, bool)`

GetRiskLevelOk returns a tuple with the RiskLevel field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRiskLevel

`func (o *JitPendingRequestResponse) SetRiskLevel(v string)`

SetRiskLevel sets RiskLevel field to given value.

### HasRiskLevel

`func (o *JitPendingRequestResponse) HasRiskLevel() bool`

HasRiskLevel returns a boolean if a field has been set.

### GetOnBehalfOf

`func (o *JitPendingRequestResponse) GetOnBehalfOf() string`

GetOnBehalfOf returns the OnBehalfOf field if non-nil, zero value otherwise.

### GetOnBehalfOfOk

`func (o *JitPendingRequestResponse) GetOnBehalfOfOk() (*string, bool)`

GetOnBehalfOfOk returns a tuple with the OnBehalfOf field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOnBehalfOf

`func (o *JitPendingRequestResponse) SetOnBehalfOf(v string)`

SetOnBehalfOf sets OnBehalfOf field to given value.

### HasOnBehalfOf

`func (o *JitPendingRequestResponse) HasOnBehalfOf() bool`

HasOnBehalfOf returns a boolean if a field has been set.

### SetOnBehalfOfNil

`func (o *JitPendingRequestResponse) SetOnBehalfOfNil(b bool)`

 SetOnBehalfOfNil sets the value for OnBehalfOf to be an explicit nil

### UnsetOnBehalfOf
`func (o *JitPendingRequestResponse) UnsetOnBehalfOf()`

UnsetOnBehalfOf ensures that no value is present for OnBehalfOf, not even an explicit nil
### GetDelegationConsentRequired

`func (o *JitPendingRequestResponse) GetDelegationConsentRequired() bool`

GetDelegationConsentRequired returns the DelegationConsentRequired field if non-nil, zero value otherwise.

### GetDelegationConsentRequiredOk

`func (o *JitPendingRequestResponse) GetDelegationConsentRequiredOk() (*bool, bool)`

GetDelegationConsentRequiredOk returns a tuple with the DelegationConsentRequired field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDelegationConsentRequired

`func (o *JitPendingRequestResponse) SetDelegationConsentRequired(v bool)`

SetDelegationConsentRequired sets DelegationConsentRequired field to given value.

### HasDelegationConsentRequired

`func (o *JitPendingRequestResponse) HasDelegationConsentRequired() bool`

HasDelegationConsentRequired returns a boolean if a field has been set.

### GetYourConsentRequired

`func (o *JitPendingRequestResponse) GetYourConsentRequired() bool`

GetYourConsentRequired returns the YourConsentRequired field if non-nil, zero value otherwise.

### GetYourConsentRequiredOk

`func (o *JitPendingRequestResponse) GetYourConsentRequiredOk() (*bool, bool)`

GetYourConsentRequiredOk returns a tuple with the YourConsentRequired field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetYourConsentRequired

`func (o *JitPendingRequestResponse) SetYourConsentRequired(v bool)`

SetYourConsentRequired sets YourConsentRequired field to given value.

### HasYourConsentRequired

`func (o *JitPendingRequestResponse) HasYourConsentRequired() bool`

HasYourConsentRequired returns a boolean if a field has been set.

### GetCanDecide

`func (o *JitPendingRequestResponse) GetCanDecide() bool`

GetCanDecide returns the CanDecide field if non-nil, zero value otherwise.

### GetCanDecideOk

`func (o *JitPendingRequestResponse) GetCanDecideOk() (*bool, bool)`

GetCanDecideOk returns a tuple with the CanDecide field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCanDecide

`func (o *JitPendingRequestResponse) SetCanDecide(v bool)`

SetCanDecide sets CanDecide field to given value.

### HasCanDecide

`func (o *JitPendingRequestResponse) HasCanDecide() bool`

HasCanDecide returns a boolean if a field has been set.

### GetReason

`func (o *JitPendingRequestResponse) GetReason() string`

GetReason returns the Reason field if non-nil, zero value otherwise.

### GetReasonOk

`func (o *JitPendingRequestResponse) GetReasonOk() (*string, bool)`

GetReasonOk returns a tuple with the Reason field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReason

`func (o *JitPendingRequestResponse) SetReason(v string)`

SetReason sets Reason field to given value.

### HasReason

`func (o *JitPendingRequestResponse) HasReason() bool`

HasReason returns a boolean if a field has been set.

### SetReasonNil

`func (o *JitPendingRequestResponse) SetReasonNil(b bool)`

 SetReasonNil sets the value for Reason to be an explicit nil

### UnsetReason
`func (o *JitPendingRequestResponse) UnsetReason()`

UnsetReason ensures that no value is present for Reason, not even an explicit nil
### GetReasonDescription

`func (o *JitPendingRequestResponse) GetReasonDescription() string`

GetReasonDescription returns the ReasonDescription field if non-nil, zero value otherwise.

### GetReasonDescriptionOk

`func (o *JitPendingRequestResponse) GetReasonDescriptionOk() (*string, bool)`

GetReasonDescriptionOk returns a tuple with the ReasonDescription field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetReasonDescription

`func (o *JitPendingRequestResponse) SetReasonDescription(v string)`

SetReasonDescription sets ReasonDescription field to given value.

### HasReasonDescription

`func (o *JitPendingRequestResponse) HasReasonDescription() bool`

HasReasonDescription returns a boolean if a field has been set.

### SetReasonDescriptionNil

`func (o *JitPendingRequestResponse) SetReasonDescriptionNil(b bool)`

 SetReasonDescriptionNil sets the value for ReasonDescription to be an explicit nil

### UnsetReasonDescription
`func (o *JitPendingRequestResponse) UnsetReasonDescription()`

UnsetReasonDescription ensures that no value is present for ReasonDescription, not even an explicit nil
### GetRequestedTtl

`func (o *JitPendingRequestResponse) GetRequestedTtl() int32`

GetRequestedTtl returns the RequestedTtl field if non-nil, zero value otherwise.

### GetRequestedTtlOk

`func (o *JitPendingRequestResponse) GetRequestedTtlOk() (*int32, bool)`

GetRequestedTtlOk returns a tuple with the RequestedTtl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRequestedTtl

`func (o *JitPendingRequestResponse) SetRequestedTtl(v int32)`

SetRequestedTtl sets RequestedTtl field to given value.

### HasRequestedTtl

`func (o *JitPendingRequestResponse) HasRequestedTtl() bool`

HasRequestedTtl returns a boolean if a field has been set.

### GetCreatedAt

`func (o *JitPendingRequestResponse) GetCreatedAt() time.Time`

GetCreatedAt returns the CreatedAt field if non-nil, zero value otherwise.

### GetCreatedAtOk

`func (o *JitPendingRequestResponse) GetCreatedAtOk() (*time.Time, bool)`

GetCreatedAtOk returns a tuple with the CreatedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCreatedAt

`func (o *JitPendingRequestResponse) SetCreatedAt(v time.Time)`

SetCreatedAt sets CreatedAt field to given value.

### HasCreatedAt

`func (o *JitPendingRequestResponse) HasCreatedAt() bool`

HasCreatedAt returns a boolean if a field has been set.

### GetExpiresAt

`func (o *JitPendingRequestResponse) GetExpiresAt() time.Time`

GetExpiresAt returns the ExpiresAt field if non-nil, zero value otherwise.

### GetExpiresAtOk

`func (o *JitPendingRequestResponse) GetExpiresAtOk() (*time.Time, bool)`

GetExpiresAtOk returns a tuple with the ExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresAt

`func (o *JitPendingRequestResponse) SetExpiresAt(v time.Time)`

SetExpiresAt sets ExpiresAt field to given value.

### HasExpiresAt

`func (o *JitPendingRequestResponse) HasExpiresAt() bool`

HasExpiresAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


