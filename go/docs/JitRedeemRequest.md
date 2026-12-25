# JitRedeemRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**GrantId** | Pointer to **string** | Only when the caller authenticates with the agent credential: the &#x60;grant_id&#x60; of the token response (the token&#39;s &#x60;jti&#x60;). Leave it out when the Authorization header carries the just-in-time token itself. | [optional] 
**CallSha256** | Pointer to **string** | Digest of the exact call that is about to run: lower-case hex SHA-256 of the RFC 8785 canonical JSON of {\&quot;arguments\&quot;: &lt;arguments object&gt;, \&quot;name\&quot;: &lt;tool or action name&gt;}. Required when the grant is bound to a call. | [optional] 
**Amount** | Pointer to **string** | Amount of the call that is about to run, as a decimal string. Required when the grant carries an amount and is not bound to a call. | [optional] 
**Currency** | Pointer to **string** | ISO 4217 code of &#x60;amount&#x60;. | [optional] 

## Methods

### NewJitRedeemRequest

`func NewJitRedeemRequest() *JitRedeemRequest`

NewJitRedeemRequest instantiates a new JitRedeemRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewJitRedeemRequestWithDefaults

`func NewJitRedeemRequestWithDefaults() *JitRedeemRequest`

NewJitRedeemRequestWithDefaults instantiates a new JitRedeemRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetGrantId

`func (o *JitRedeemRequest) GetGrantId() string`

GetGrantId returns the GrantId field if non-nil, zero value otherwise.

### GetGrantIdOk

`func (o *JitRedeemRequest) GetGrantIdOk() (*string, bool)`

GetGrantIdOk returns a tuple with the GrantId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetGrantId

`func (o *JitRedeemRequest) SetGrantId(v string)`

SetGrantId sets GrantId field to given value.

### HasGrantId

`func (o *JitRedeemRequest) HasGrantId() bool`

HasGrantId returns a boolean if a field has been set.

### GetCallSha256

`func (o *JitRedeemRequest) GetCallSha256() string`

GetCallSha256 returns the CallSha256 field if non-nil, zero value otherwise.

### GetCallSha256Ok

`func (o *JitRedeemRequest) GetCallSha256Ok() (*string, bool)`

GetCallSha256Ok returns a tuple with the CallSha256 field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCallSha256

`func (o *JitRedeemRequest) SetCallSha256(v string)`

SetCallSha256 sets CallSha256 field to given value.

### HasCallSha256

`func (o *JitRedeemRequest) HasCallSha256() bool`

HasCallSha256 returns a boolean if a field has been set.

### GetAmount

`func (o *JitRedeemRequest) GetAmount() string`

GetAmount returns the Amount field if non-nil, zero value otherwise.

### GetAmountOk

`func (o *JitRedeemRequest) GetAmountOk() (*string, bool)`

GetAmountOk returns a tuple with the Amount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAmount

`func (o *JitRedeemRequest) SetAmount(v string)`

SetAmount sets Amount field to given value.

### HasAmount

`func (o *JitRedeemRequest) HasAmount() bool`

HasAmount returns a boolean if a field has been set.

### GetCurrency

`func (o *JitRedeemRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *JitRedeemRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *JitRedeemRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *JitRedeemRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


