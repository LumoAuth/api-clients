# AdminMcpServersServerKeyCreateResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ServerId** | Pointer to **string** |  | [optional] 
**Kid** | Pointer to **string** | Key id: the first 16 hexadecimal characters of SHA-256 over the public key. | [optional] 
**ServerKey** | Pointer to **NullableString** | lmsk_…: the private key, shown once. null when you registered your own public key. | [optional] 
**Keys** | Pointer to **[]map[string]interface{}** |  | [optional] 

## Methods

### NewAdminMcpServersServerKeyCreateResponseData

`func NewAdminMcpServersServerKeyCreateResponseData() *AdminMcpServersServerKeyCreateResponseData`

NewAdminMcpServersServerKeyCreateResponseData instantiates a new AdminMcpServersServerKeyCreateResponseData object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpServersServerKeyCreateResponseDataWithDefaults

`func NewAdminMcpServersServerKeyCreateResponseDataWithDefaults() *AdminMcpServersServerKeyCreateResponseData`

NewAdminMcpServersServerKeyCreateResponseDataWithDefaults instantiates a new AdminMcpServersServerKeyCreateResponseData object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetServerId

`func (o *AdminMcpServersServerKeyCreateResponseData) GetServerId() string`

GetServerId returns the ServerId field if non-nil, zero value otherwise.

### GetServerIdOk

`func (o *AdminMcpServersServerKeyCreateResponseData) GetServerIdOk() (*string, bool)`

GetServerIdOk returns a tuple with the ServerId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerId

`func (o *AdminMcpServersServerKeyCreateResponseData) SetServerId(v string)`

SetServerId sets ServerId field to given value.

### HasServerId

`func (o *AdminMcpServersServerKeyCreateResponseData) HasServerId() bool`

HasServerId returns a boolean if a field has been set.

### GetKid

`func (o *AdminMcpServersServerKeyCreateResponseData) GetKid() string`

GetKid returns the Kid field if non-nil, zero value otherwise.

### GetKidOk

`func (o *AdminMcpServersServerKeyCreateResponseData) GetKidOk() (*string, bool)`

GetKidOk returns a tuple with the Kid field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKid

`func (o *AdminMcpServersServerKeyCreateResponseData) SetKid(v string)`

SetKid sets Kid field to given value.

### HasKid

`func (o *AdminMcpServersServerKeyCreateResponseData) HasKid() bool`

HasKid returns a boolean if a field has been set.

### GetServerKey

`func (o *AdminMcpServersServerKeyCreateResponseData) GetServerKey() string`

GetServerKey returns the ServerKey field if non-nil, zero value otherwise.

### GetServerKeyOk

`func (o *AdminMcpServersServerKeyCreateResponseData) GetServerKeyOk() (*string, bool)`

GetServerKeyOk returns a tuple with the ServerKey field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetServerKey

`func (o *AdminMcpServersServerKeyCreateResponseData) SetServerKey(v string)`

SetServerKey sets ServerKey field to given value.

### HasServerKey

`func (o *AdminMcpServersServerKeyCreateResponseData) HasServerKey() bool`

HasServerKey returns a boolean if a field has been set.

### SetServerKeyNil

`func (o *AdminMcpServersServerKeyCreateResponseData) SetServerKeyNil(b bool)`

 SetServerKeyNil sets the value for ServerKey to be an explicit nil

### UnsetServerKey
`func (o *AdminMcpServersServerKeyCreateResponseData) UnsetServerKey()`

UnsetServerKey ensures that no value is present for ServerKey, not even an explicit nil
### GetKeys

`func (o *AdminMcpServersServerKeyCreateResponseData) GetKeys() []map[string]interface{}`

GetKeys returns the Keys field if non-nil, zero value otherwise.

### GetKeysOk

`func (o *AdminMcpServersServerKeyCreateResponseData) GetKeysOk() (*[]map[string]interface{}, bool)`

GetKeysOk returns a tuple with the Keys field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetKeys

`func (o *AdminMcpServersServerKeyCreateResponseData) SetKeys(v []map[string]interface{})`

SetKeys sets Keys field to given value.

### HasKeys

`func (o *AdminMcpServersServerKeyCreateResponseData) HasKeys() bool`

HasKeys returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


