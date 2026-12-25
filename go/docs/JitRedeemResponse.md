# JitRedeemResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Redeemed** | Pointer to **bool** |  | [optional] 
**GrantId** | Pointer to **string** |  | [optional] 
**AgentId** | Pointer to **string** |  | [optional] 
**TaskId** | Pointer to **string** |  | [optional] 
**AuthorizationDetails** | Pointer to **map[string]interface{}** | What was approved. | [optional] 
**CallSha256** | Pointer to **string** |  | [optional] 
**Amount** | Pointer to **string** |  | [optional] 
**Currency** | Pointer to **string** |  | [optional] 
**Use** | Pointer to **int32** | Number of this use, counted from 1. | [optional] 
**MaxUses** | Pointer to **int32** | Absent for a grant without a use count. | [optional] 
**UsesRemaining** | Pointer to **int32** | Absent for a grant without a use count. | [optional] 
**ExpiresAt** | Pointer to **time.Time** |  | [optional] 

## Methods

### NewJitRedeemResponse

`func NewJitRedeemResponse() *JitRedeemResponse`

NewJitRedeemResponse instantiates a new JitRedeemResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewJitRedeemResponseWithDefaults

`func NewJitRedeemResponseWithDefaults() *JitRedeemResponse`

NewJitRedeemResponseWithDefaults instantiates a new JitRedeemResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetRedeemed

`func (o *JitRedeemResponse) GetRedeemed() bool`

GetRedeemed returns the Redeemed field if non-nil, zero value otherwise.

### GetRedeemedOk

`func (o *JitRedeemResponse) GetRedeemedOk() (*bool, bool)`

GetRedeemedOk returns a tuple with the Redeemed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRedeemed

`func (o *JitRedeemResponse) SetRedeemed(v bool)`

SetRedeemed sets Redeemed field to given value.

### HasRedeemed

`func (o *JitRedeemResponse) HasRedeemed() bool`

HasRedeemed returns a boolean if a field has been set.

### GetGrantId

`func (o *JitRedeemResponse) GetGrantId() string`

GetGrantId returns the GrantId field if non-nil, zero value otherwise.

### GetGrantIdOk

`func (o *JitRedeemResponse) GetGrantIdOk() (*string, bool)`

GetGrantIdOk returns a tuple with the GrantId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGrantId

`func (o *JitRedeemResponse) SetGrantId(v string)`

SetGrantId sets GrantId field to given value.

### HasGrantId

`func (o *JitRedeemResponse) HasGrantId() bool`

HasGrantId returns a boolean if a field has been set.

### GetAgentId

`func (o *JitRedeemResponse) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *JitRedeemResponse) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *JitRedeemResponse) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *JitRedeemResponse) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### GetTaskId

`func (o *JitRedeemResponse) GetTaskId() string`

GetTaskId returns the TaskId field if non-nil, zero value otherwise.

### GetTaskIdOk

`func (o *JitRedeemResponse) GetTaskIdOk() (*string, bool)`

GetTaskIdOk returns a tuple with the TaskId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTaskId

`func (o *JitRedeemResponse) SetTaskId(v string)`

SetTaskId sets TaskId field to given value.

### HasTaskId

`func (o *JitRedeemResponse) HasTaskId() bool`

HasTaskId returns a boolean if a field has been set.

### GetAuthorizationDetails

`func (o *JitRedeemResponse) GetAuthorizationDetails() map[string]interface{}`

GetAuthorizationDetails returns the AuthorizationDetails field if non-nil, zero value otherwise.

### GetAuthorizationDetailsOk

`func (o *JitRedeemResponse) GetAuthorizationDetailsOk() (*map[string]interface{}, bool)`

GetAuthorizationDetailsOk returns a tuple with the AuthorizationDetails field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAuthorizationDetails

`func (o *JitRedeemResponse) SetAuthorizationDetails(v map[string]interface{})`

SetAuthorizationDetails sets AuthorizationDetails field to given value.

### HasAuthorizationDetails

`func (o *JitRedeemResponse) HasAuthorizationDetails() bool`

HasAuthorizationDetails returns a boolean if a field has been set.

### GetCallSha256

`func (o *JitRedeemResponse) GetCallSha256() string`

GetCallSha256 returns the CallSha256 field if non-nil, zero value otherwise.

### GetCallSha256Ok

`func (o *JitRedeemResponse) GetCallSha256Ok() (*string, bool)`

GetCallSha256Ok returns a tuple with the CallSha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCallSha256

`func (o *JitRedeemResponse) SetCallSha256(v string)`

SetCallSha256 sets CallSha256 field to given value.

### HasCallSha256

`func (o *JitRedeemResponse) HasCallSha256() bool`

HasCallSha256 returns a boolean if a field has been set.

### GetAmount

`func (o *JitRedeemResponse) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *JitRedeemResponse) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *JitRedeemResponse) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *JitRedeemResponse) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *JitRedeemResponse) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *JitRedeemResponse) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *JitRedeemResponse) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *JitRedeemResponse) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### GetUse

`func (o *JitRedeemResponse) GetUse() int32`

GetUse returns the Use field if non-nil, zero value otherwise.

### GetUseOk

`func (o *JitRedeemResponse) GetUseOk() (*int32, bool)`

GetUseOk returns a tuple with the Use field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUse

`func (o *JitRedeemResponse) SetUse(v int32)`

SetUse sets Use field to given value.

### HasUse

`func (o *JitRedeemResponse) HasUse() bool`

HasUse returns a boolean if a field has been set.

### GetMaxUses

`func (o *JitRedeemResponse) GetMaxUses() int32`

GetMaxUses returns the MaxUses field if non-nil, zero value otherwise.

### GetMaxUsesOk

`func (o *JitRedeemResponse) GetMaxUsesOk() (*int32, bool)`

GetMaxUsesOk returns a tuple with the MaxUses field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUses

`func (o *JitRedeemResponse) SetMaxUses(v int32)`

SetMaxUses sets MaxUses field to given value.

### HasMaxUses

`func (o *JitRedeemResponse) HasMaxUses() bool`

HasMaxUses returns a boolean if a field has been set.

### GetUsesRemaining

`func (o *JitRedeemResponse) GetUsesRemaining() int32`

GetUsesRemaining returns the UsesRemaining field if non-nil, zero value otherwise.

### GetUsesRemainingOk

`func (o *JitRedeemResponse) GetUsesRemainingOk() (*int32, bool)`

GetUsesRemainingOk returns a tuple with the UsesRemaining field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetUsesRemaining

`func (o *JitRedeemResponse) SetUsesRemaining(v int32)`

SetUsesRemaining sets UsesRemaining field to given value.

### HasUsesRemaining

`func (o *JitRedeemResponse) HasUsesRemaining() bool`

HasUsesRemaining returns a boolean if a field has been set.

### GetExpiresAt

`func (o *JitRedeemResponse) GetExpiresAt() time.Time`

GetExpiresAt returns the ExpiresAt field if non-nil, zero value otherwise.

### GetExpiresAtOk

`func (o *JitRedeemResponse) GetExpiresAtOk() (*time.Time, bool)`

GetExpiresAtOk returns a tuple with the ExpiresAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetExpiresAt

`func (o *JitRedeemResponse) SetExpiresAt(v time.Time)`

SetExpiresAt sets ExpiresAt field to given value.

### HasExpiresAt

`func (o *JitRedeemResponse) HasExpiresAt() bool`

HasExpiresAt returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


