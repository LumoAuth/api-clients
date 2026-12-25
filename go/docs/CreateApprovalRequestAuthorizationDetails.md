# CreateApprovalRequestAuthorizationDetails

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Type** | Pointer to **string** | Required. The resource that the action is on. | [optional] 
**Actions** | Pointer to **[]string** |  | [optional] 
**Identifier** | Pointer to **string** |  | [optional] 
**Amount** | Pointer to **string** | Decimal string, greater than zero, no more decimal places than the currency has. A JSON number is refused. | [optional] 
**Currency** | Pointer to **string** | ISO 4217 code in upper case. Required with amount. | [optional] 
**MaxUses** | Pointer to **int32** | How often the approval may be redeemed. | [optional] [default to 1]
**CallSha256** | Pointer to **string** | Digest of the exact call. The approval is then redeemable for that call only. | [optional] 

## Methods

### NewCreateApprovalRequestAuthorizationDetails

`func NewCreateApprovalRequestAuthorizationDetails() *CreateApprovalRequestAuthorizationDetails`

NewCreateApprovalRequestAuthorizationDetails instantiates a new CreateApprovalRequestAuthorizationDetails object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCreateApprovalRequestAuthorizationDetailsWithDefaults

`func NewCreateApprovalRequestAuthorizationDetailsWithDefaults() *CreateApprovalRequestAuthorizationDetails`

NewCreateApprovalRequestAuthorizationDetailsWithDefaults instantiates a new CreateApprovalRequestAuthorizationDetails object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetType

`func (o *CreateApprovalRequestAuthorizationDetails) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *CreateApprovalRequestAuthorizationDetails) SetType(v string)`

SetType sets Type field to given value.

### HasType

`func (o *CreateApprovalRequestAuthorizationDetails) HasType() bool`

HasType returns a boolean if a field has been set.

### GetActions

`func (o *CreateApprovalRequestAuthorizationDetails) GetActions() []string`

GetActions returns the Actions field if non-nil, zero value otherwise.

### GetActionsOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetActionsOk() (*[]string, bool)`

GetActionsOk returns a tuple with the Actions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActions

`func (o *CreateApprovalRequestAuthorizationDetails) SetActions(v []string)`

SetActions sets Actions field to given value.

### HasActions

`func (o *CreateApprovalRequestAuthorizationDetails) HasActions() bool`

HasActions returns a boolean if a field has been set.

### GetIdentifier

`func (o *CreateApprovalRequestAuthorizationDetails) GetIdentifier() string`

GetIdentifier returns the Identifier field if non-nil, zero value otherwise.

### GetIdentifierOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetIdentifierOk() (*string, bool)`

GetIdentifierOk returns a tuple with the Identifier field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIdentifier

`func (o *CreateApprovalRequestAuthorizationDetails) SetIdentifier(v string)`

SetIdentifier sets Identifier field to given value.

### HasIdentifier

`func (o *CreateApprovalRequestAuthorizationDetails) HasIdentifier() bool`

HasIdentifier returns a boolean if a field has been set.

### GetAmount

`func (o *CreateApprovalRequestAuthorizationDetails) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *CreateApprovalRequestAuthorizationDetails) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *CreateApprovalRequestAuthorizationDetails) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *CreateApprovalRequestAuthorizationDetails) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *CreateApprovalRequestAuthorizationDetails) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *CreateApprovalRequestAuthorizationDetails) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### GetMaxUses

`func (o *CreateApprovalRequestAuthorizationDetails) GetMaxUses() int32`

GetMaxUses returns the MaxUses field if non-nil, zero value otherwise.

### GetMaxUsesOk

`func (o *CreateApprovalRequestAuthorizationDetails) GetMaxUsesOk() (*int32, bool)`

GetMaxUsesOk returns a tuple with the MaxUses field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxUses

`func (o *CreateApprovalRequestAuthorizationDetails) SetMaxUses(v int32)`

SetMaxUses sets MaxUses field to given value.

### HasMaxUses

`func (o *CreateApprovalRequestAuthorizationDetails) HasMaxUses() bool`

HasMaxUses returns a boolean if a field has been set.

### GetCallSha256

`func (o *CreateApprovalRequestAuthorizationDetails) GetCallSha256() string`

GetCallSha256 returns the CallSha256 field if non-nil, zero value otherwise.

### GetCallSha256Ok

`func (o *CreateApprovalRequestAuthorizationDetails) GetCallSha256Ok() (*string, bool)`

GetCallSha256Ok returns a tuple with the CallSha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCallSha256

`func (o *CreateApprovalRequestAuthorizationDetails) SetCallSha256(v string)`

SetCallSha256 sets CallSha256 field to given value.

### HasCallSha256

`func (o *CreateApprovalRequestAuthorizationDetails) HasCallSha256() bool`

HasCallSha256 returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


