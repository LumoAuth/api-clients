# CrossAppAccessIssuerWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Issuer** | Pointer to **string** | https issuer URL, as in the iss claim. Unique in the organization. | [optional] 
**JwksUri** | Pointer to **NullableString** | https address of the provider&#39;s public keys, publicly reachable. | [optional] 
**AllowedClientId** | Pointer to **NullableString** | client_id of a confidential client of the organization. | [optional] 
**AllowedRedeemingClientIds** | Pointer to **[]string** |  | [optional] 
**Enabled** | Pointer to **bool** |  | [optional] [default to true]

## Methods

### NewCrossAppAccessIssuerWrite

`func NewCrossAppAccessIssuerWrite() *CrossAppAccessIssuerWrite`

NewCrossAppAccessIssuerWrite instantiates a new CrossAppAccessIssuerWrite object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCrossAppAccessIssuerWriteWithDefaults

`func NewCrossAppAccessIssuerWriteWithDefaults() *CrossAppAccessIssuerWrite`

NewCrossAppAccessIssuerWriteWithDefaults instantiates a new CrossAppAccessIssuerWrite object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetIssuer

`func (o *CrossAppAccessIssuerWrite) GetIssuer() string`

GetIssuer returns the Issuer field if non-nil, zero value otherwise.

### GetIssuerOk

`func (o *CrossAppAccessIssuerWrite) GetIssuerOk() (*string, bool)`

GetIssuerOk returns a tuple with the Issuer field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetIssuer

`func (o *CrossAppAccessIssuerWrite) SetIssuer(v string)`

SetIssuer sets Issuer field to given value.

### HasIssuer

`func (o *CrossAppAccessIssuerWrite) HasIssuer() bool`

HasIssuer returns a boolean if a field has been set.

### GetJwksUri

`func (o *CrossAppAccessIssuerWrite) GetJwksUri() string`

GetJwksUri returns the JwksUri field if non-nil, zero value otherwise.

### GetJwksUriOk

`func (o *CrossAppAccessIssuerWrite) GetJwksUriOk() (*string, bool)`

GetJwksUriOk returns a tuple with the JwksUri field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetJwksUri

`func (o *CrossAppAccessIssuerWrite) SetJwksUri(v string)`

SetJwksUri sets JwksUri field to given value.

### HasJwksUri

`func (o *CrossAppAccessIssuerWrite) HasJwksUri() bool`

HasJwksUri returns a boolean if a field has been set.

### SetJwksUriNil

`func (o *CrossAppAccessIssuerWrite) SetJwksUriNil(b bool)`

 SetJwksUriNil sets the value for JwksUri to be an explicit nil

### UnsetJwksUri
`func (o *CrossAppAccessIssuerWrite) UnsetJwksUri()`

UnsetJwksUri ensures that no value is present for JwksUri, not even an explicit nil
### GetAllowedClientId

`func (o *CrossAppAccessIssuerWrite) GetAllowedClientId() string`

GetAllowedClientId returns the AllowedClientId field if non-nil, zero value otherwise.

### GetAllowedClientIdOk

`func (o *CrossAppAccessIssuerWrite) GetAllowedClientIdOk() (*string, bool)`

GetAllowedClientIdOk returns a tuple with the AllowedClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedClientId

`func (o *CrossAppAccessIssuerWrite) SetAllowedClientId(v string)`

SetAllowedClientId sets AllowedClientId field to given value.

### HasAllowedClientId

`func (o *CrossAppAccessIssuerWrite) HasAllowedClientId() bool`

HasAllowedClientId returns a boolean if a field has been set.

### SetAllowedClientIdNil

`func (o *CrossAppAccessIssuerWrite) SetAllowedClientIdNil(b bool)`

 SetAllowedClientIdNil sets the value for AllowedClientId to be an explicit nil

### UnsetAllowedClientId
`func (o *CrossAppAccessIssuerWrite) UnsetAllowedClientId()`

UnsetAllowedClientId ensures that no value is present for AllowedClientId, not even an explicit nil
### GetAllowedRedeemingClientIds

`func (o *CrossAppAccessIssuerWrite) GetAllowedRedeemingClientIds() []string`

GetAllowedRedeemingClientIds returns the AllowedRedeemingClientIds field if non-nil, zero value otherwise.

### GetAllowedRedeemingClientIdsOk

`func (o *CrossAppAccessIssuerWrite) GetAllowedRedeemingClientIdsOk() (*[]string, bool)`

GetAllowedRedeemingClientIdsOk returns a tuple with the AllowedRedeemingClientIds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedRedeemingClientIds

`func (o *CrossAppAccessIssuerWrite) SetAllowedRedeemingClientIds(v []string)`

SetAllowedRedeemingClientIds sets AllowedRedeemingClientIds field to given value.

### HasAllowedRedeemingClientIds

`func (o *CrossAppAccessIssuerWrite) HasAllowedRedeemingClientIds() bool`

HasAllowedRedeemingClientIds returns a boolean if a field has been set.

### SetAllowedRedeemingClientIdsNil

`func (o *CrossAppAccessIssuerWrite) SetAllowedRedeemingClientIdsNil(b bool)`

 SetAllowedRedeemingClientIdsNil sets the value for AllowedRedeemingClientIds to be an explicit nil

### UnsetAllowedRedeemingClientIds
`func (o *CrossAppAccessIssuerWrite) UnsetAllowedRedeemingClientIds()`

UnsetAllowedRedeemingClientIds ensures that no value is present for AllowedRedeemingClientIds, not even an explicit nil
### GetEnabled

`func (o *CrossAppAccessIssuerWrite) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *CrossAppAccessIssuerWrite) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *CrossAppAccessIssuerWrite) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *CrossAppAccessIssuerWrite) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


