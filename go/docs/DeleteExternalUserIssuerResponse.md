# DeleteExternalUserIssuerResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Message** | Pointer to **string** |  | [optional] 
**RevokedTokens** | Pointer to **int32** |  | [optional] 
**AccountsKept** | Pointer to **int32** |  | [optional] 

## Methods

### NewDeleteExternalUserIssuerResponse

`func NewDeleteExternalUserIssuerResponse() *DeleteExternalUserIssuerResponse`

NewDeleteExternalUserIssuerResponse instantiates a new DeleteExternalUserIssuerResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewDeleteExternalUserIssuerResponseWithDefaults

`func NewDeleteExternalUserIssuerResponseWithDefaults() *DeleteExternalUserIssuerResponse`

NewDeleteExternalUserIssuerResponseWithDefaults instantiates a new DeleteExternalUserIssuerResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMessage

`func (o *DeleteExternalUserIssuerResponse) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *DeleteExternalUserIssuerResponse) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *DeleteExternalUserIssuerResponse) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *DeleteExternalUserIssuerResponse) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetRevokedTokens

`func (o *DeleteExternalUserIssuerResponse) GetRevokedTokens() int32`

GetRevokedTokens returns the RevokedTokens field if non-nil, zero value otherwise.

### GetRevokedTokensOk

`func (o *DeleteExternalUserIssuerResponse) GetRevokedTokensOk() (*int32, bool)`

GetRevokedTokensOk returns a tuple with the RevokedTokens field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRevokedTokens

`func (o *DeleteExternalUserIssuerResponse) SetRevokedTokens(v int32)`

SetRevokedTokens sets RevokedTokens field to given value.

### HasRevokedTokens

`func (o *DeleteExternalUserIssuerResponse) HasRevokedTokens() bool`

HasRevokedTokens returns a boolean if a field has been set.

### GetAccountsKept

`func (o *DeleteExternalUserIssuerResponse) GetAccountsKept() int32`

GetAccountsKept returns the AccountsKept field if non-nil, zero value otherwise.

### GetAccountsKeptOk

`func (o *DeleteExternalUserIssuerResponse) GetAccountsKeptOk() (*int32, bool)`

GetAccountsKeptOk returns a tuple with the AccountsKept field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAccountsKept

`func (o *DeleteExternalUserIssuerResponse) SetAccountsKept(v int32)`

SetAccountsKept sets AccountsKept field to given value.

### HasAccountsKept

`func (o *DeleteExternalUserIssuerResponse) HasAccountsKept() bool`

HasAccountsKept returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


