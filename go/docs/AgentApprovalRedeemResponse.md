# AgentApprovalRedeemResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Redeemed** | Pointer to **bool** |  | [optional] 
**AgentId** | Pointer to **string** |  | [optional] 
**TaskId** | Pointer to **string** |  | [optional] 
**AuthorizationDetails** | Pointer to **map[string]interface{}** | What was approved; absent for a request without a structured action. | [optional] 
**CallSha256** | Pointer to **string** |  | [optional] 
**Amount** | Pointer to **string** |  | [optional] 
**Currency** | Pointer to **string** |  | [optional] 
**Use** | Pointer to **int32** |  | [optional] 
**MaxUses** | Pointer to **int32** |  | [optional] 
**UsesRemaining** | Pointer to **int32** |  | [optional] 
**ExpiresAt** | Pointer to **time.Time** | Until when the remaining uses can be redeemed. | [optional] 

## Methods

### NewAgentApprovalRedeemResponse

`func NewAgentApprovalRedeemResponse() *AgentApprovalRedeemResponse`

NewAgentApprovalRedeemResponse instantiates a new AgentApprovalRedeemResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAgentApprovalRedeemResponseWithDefaults

`func NewAgentApprovalRedeemResponseWithDefaults() *AgentApprovalRedeemResponse`

NewAgentApprovalRedeemResponseWithDefaults instantiates a new AgentApprovalRedeemResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRedeemed

`func (o *AgentApprovalRedeemResponse) GetRedeemed() bool`

GetRedeemed returns the Redeemed field if non-nil, zero value otherwise.

### GetRedeemedOk

`func (o *AgentApprovalRedeemResponse) GetRedeemedOk() (*bool, bool)`

GetRedeemedOk returns a tuple with the Redeemed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRedeemed

`func (o *AgentApprovalRedeemResponse) SetRedeemed(v bool)`

SetRedeemed sets Redeemed field to given value.

### HasRedeemed

`func (o *AgentApprovalRedeemResponse) HasRedeemed() bool`

HasRedeemed returns a boolean if a field has been set.

### GetAgentId

`func (o *AgentApprovalRedeemResponse) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *AgentApprovalRedeemResponse) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *AgentApprovalRedeemResponse) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *AgentApprovalRedeemResponse) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### GetTaskId

`func (o *AgentApprovalRedeemResponse) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *AgentApprovalRedeemResponse) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *AgentApprovalRedeemResponse) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *AgentApprovalRedeemResponse) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### GetAuthorizationDetails

`func (o *AgentApprovalRedeemResponse) GetAuthorizationDetails() map[string]interface{}`

GetAuthorizationDetails returns the AuthorizationDetails field if non-nil, zero value otherwise.

### GetAuthorizationDetailsOk

`func (o *AgentApprovalRedeemResponse) GetAuthorizationDetailsOk() (*map[string]interface{}, bool)`

GetAuthorizationDetailsOk returns a tuple with the AuthorizationDetails field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuthorizationDetails

`func (o *AgentApprovalRedeemResponse) SetAuthorizationDetails(v map[string]interface{})`

SetAuthorizationDetails sets AuthorizationDetails field to given value.

### HasAuthorizationDetails

`func (o *AgentApprovalRedeemResponse) HasAuthorizationDetails() bool`

HasAuthorizationDetails returns a boolean if a field has been set.

### GetCallSha256

`func (o *AgentApprovalRedeemResponse) GetCallSha256() string`

GetCallSha256 returns the CallSha256 field if non-nil, zero value otherwise.

### GetCallSha256Ok

`func (o *AgentApprovalRedeemResponse) GetCallSha256Ok() (*string, bool)`

GetCallSha256Ok returns a tuple with the CallSha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCallSha256

`func (o *AgentApprovalRedeemResponse) SetCallSha256(v string)`

SetCallSha256 sets CallSha256 field to given value.

### HasCallSha256

`func (o *AgentApprovalRedeemResponse) HasCallSha256() bool`

HasCallSha256 returns a boolean if a field has been set.

### GetAmount

`func (o *AgentApprovalRedeemResponse) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *AgentApprovalRedeemResponse) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *AgentApprovalRedeemResponse) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *AgentApprovalRedeemResponse) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *AgentApprovalRedeemResponse) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *AgentApprovalRedeemResponse) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *AgentApprovalRedeemResponse) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *AgentApprovalRedeemResponse) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### GetUse

`func (o *AgentApprovalRedeemResponse) GetUse() int32`

GetUse returns the Use field if non-nil, zero value otherwise.

### GetUseOk

`func (o *AgentApprovalRedeemResponse) GetUseOk() (*int32, bool)`

GetUseOk returns a tuple with the Use field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUse

`func (o *AgentApprovalRedeemResponse) SetUse(v int32)`

SetUse sets Use field to given value.

### HasUse

`func (o *AgentApprovalRedeemResponse) HasUse() bool`

HasUse returns a boolean if a field has been set.

### GetMaxUses

`func (o *AgentApprovalRedeemResponse) GetMaxUses() int32`

GetMaxUses returns the MaxUses field if non-nil, zero value otherwise.

### GetMaxUsesOk

`func (o *AgentApprovalRedeemResponse) GetMaxUsesOk() (*int32, bool)`

GetMaxUsesOk returns a tuple with the MaxUses field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUses

`func (o *AgentApprovalRedeemResponse) SetMaxUses(v int32)`

SetMaxUses sets MaxUses field to given value.

### HasMaxUses

`func (o *AgentApprovalRedeemResponse) HasMaxUses() bool`

HasMaxUses returns a boolean if a field has been set.

### GetUsesRemaining

`func (o *AgentApprovalRedeemResponse) GetUsesRemaining() int32`

GetUsesRemaining returns the UsesRemaining field if non-nil, zero value otherwise.

### GetUsesRemainingOk

`func (o *AgentApprovalRedeemResponse) GetUsesRemainingOk() (*int32, bool)`

GetUsesRemainingOk returns a tuple with the UsesRemaining field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUsesRemaining

`func (o *AgentApprovalRedeemResponse) SetUsesRemaining(v int32)`

SetUsesRemaining sets UsesRemaining field to given value.

### HasUsesRemaining

`func (o *AgentApprovalRedeemResponse) HasUsesRemaining() bool`

HasUsesRemaining returns a boolean if a field has been set.

### GetExpiresAt

`func (o *AgentApprovalRedeemResponse) GetExpiresAt() time.Time`

GetExpiresAt returns the ExpiresAt field if non-nil, zero value otherwise.

### GetExpiresAtOk

`func (o *AgentApprovalRedeemResponse) GetExpiresAtOk() (*time.Time, bool)`

GetExpiresAtOk returns a tuple with the ExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresAt

`func (o *AgentApprovalRedeemResponse) SetExpiresAt(v time.Time)`

SetExpiresAt sets ExpiresAt field to given value.

### HasExpiresAt

`func (o *AgentApprovalRedeemResponse) HasExpiresAt() bool`

HasExpiresAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


